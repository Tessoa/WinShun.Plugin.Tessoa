use crate::platform::{self, Tab};
use serde_json::{Value, json};
use std::path::Path;

#[derive(Default)]
pub struct Plugin {
    english: bool,
    exe: String,
}

fn text<'a>(object: &'a Value, field: &str) -> &'a str {
    object[field].as_str().unwrap_or_default()
}

// Win顺 的 open.args 是 Windows 命令行，不经过 shell。路径本身禁止双引号和换行。
// 末尾的反斜线必须加倍，否则根目录 C:\ 会吞掉结束引号。
fn arguments(path: &str, reveal: bool, tab: Option<&Tab>) -> String {
    let op = if reveal { "reveal" } else { "open" };
    let extra = &path[path.trim_end_matches('\\').len()..];
    let mut args = format!("\"--{op}-window={path}{extra}\"");
    if let Some(t) = tab {
        args.push_str(&format!(" --in-tab={}:{}", t.hwnd, t.id));
    }
    args
}

fn setup_line(exe: &str, reveal: bool) -> String {
    // Win顺 替换 {path} 时会给路径本身加引号。
    let op = if reveal { "reveal" } else { "open" };
    format!("\"{exe}\" --{op}-window={{path}}")
}

fn pasted(input: &str) -> Option<String> {
    let s = input.trim();
    let s = s
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(s);
    let path = s.replace('/', "\\");
    platform::valid_path(&path).then_some(path)
}

fn decode_tab(data: &Value) -> Option<Tab> {
    Some(Tab {
        hwnd: text(data, "window").parse().ok()?,
        pid: u32::try_from(data["pid"].as_u64()?).ok()?,
        id: text(data, "tab").parse().ok()?,
        path: data["path"].as_str()?.to_owned(),
        state: 'c', // 仅用于生成列表；实际动作按窗口和标签编号复核。
    })
}

impl Plugin {
    pub fn configure(&mut self, params: &Value) {
        if let Some(locale) = params["locale"].as_str() {
            self.english = !locale.starts_with("zh");
        }
        if params["settings"].is_object() {
            self.exe = text(&params["settings"], "exe").to_owned();
        }
    }

    fn tr<'a>(&self, zh: &'a str, en: &'a str) -> &'a str {
        if self.english { en } else { zh }
    }

    fn setup(&self) -> Result<Vec<Value>, String> {
        let exe = platform::program(None, &self.exe)?;
        Ok([false, true]
            .into_iter()
            .map(|reveal| {
                let command = setup_line(&exe, reveal);
                let title = if reveal {
                    self.tr("复制「打开所在位置」命令", "Copy the reveal command")
                } else {
                    self.tr("复制「打开文件夹」命令", "Copy the open folder command")
                };
                json!({"id":if reveal {"reveal"} else {"open"}, "title":title,
                "subtitle":command, "copy":command, "icon":"ph:copy",
                "actions":[{"id":"copy","title":title,"key":"Enter"}]})
            })
            .collect())
    }

    fn tab_items(&self, tabs: &[Tab], input: &str, limit: usize) -> Vec<Value> {
        let search = input.to_lowercase().replace('/', "\\");
        let mut rows = Vec::new();
        let mut window = 0;
        let mut last = None;
        for tab in tabs {
            if last != Some(tab.hwnd) {
                window += 1;
                last = Some(tab.hwnd);
            }
            let path = tab.path.to_lowercase();
            if !search.split_whitespace().all(|word| path.contains(word)) {
                continue;
            }
            let name = Path::new(&tab.path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&tab.path);
            let state = match tab.state {
                'c' => self.tr("当前页", "Current"),
                'v' => self.tr("其他分屏", "Other pane"),
                _ => self.tr("后台页", "Background"),
            };
            rows.push(json!({
                "id":format!("tab-{}-{}-{}", tab.pid,tab.hwnd,tab.id),
                "title":name, "subtitle":format!("{} {window} · {state} · {}",self.tr("窗口","Window"),tab.path),
                "icon":if tab.state=='v' {"ph:columns"} else {"ph:folder-open"},
                "copy":tab.path,
                "data":{"tab":tab.id.to_string(),"pid":tab.pid,"window":tab.hwnd.to_string(),"path":tab.path},
                "actions":[
                    {"id":"switch","title":self.tr("切到这个标签页","Switch to this tab"),"key":"Enter"},
                    {"id":"copy","title":self.tr("复制完整路径","Copy full path"),"key":"Ctrl+Enter"}
                ]
            }));
            if rows.len() >= limit {
                break;
            }
        }
        rows
    }

    fn results(&self, q: &Value, limit: usize) -> Result<Vec<Value>, String> {
        match text(q, "command") {
            "setup" => self.setup(),
            "tabs" => {
                let input = text(q, "text").trim();
                let mut rows = Vec::new();
                if let Some(path) = pasted(input) {
                    rows.push(json!({"id":"path","title":self.tr("打开文件夹或定位文件","Open folder or locate file"),
                        "subtitle":path,"copy":path,"icon":"icon.png","data":{"path":path},
                        "actions":[{"id":"open","key":"Enter","title":self.tr("用 Tessoa 打开","Open in Tessoa")},
                                   {"id":"here","key":"Ctrl+Enter","title":self.tr("使用当前标签页","Use current tab")}]}));
                }
                if rows.len() < limit {
                    match platform::tabs() {
                        Ok(tabs) => {
                            if tabs.is_empty() && rows.is_empty() {
                                return Err(self
                                    .tr(
                                        "请在 Tessoa 中打开一个文件夹，或粘贴完整路径",
                                        "Open a folder in Tessoa or paste an absolute path",
                                    )
                                    .into());
                            }
                            rows.extend(self.tab_items(&tabs, input, limit - rows.len()));
                        }
                        Err(e) if rows.is_empty() => return Err(e),
                        Err(_) => {}
                    }
                }
                if rows.is_empty() {
                    return Err(self
                        .tr(
                            "没有匹配的标签页，试试目录名或完整路径",
                            "No matching tabs. Try a folder name or an absolute path.",
                        )
                        .into());
                }
                Ok(rows)
            }
            _ => Ok(vec![]),
        }
    }

    pub fn query(&self, q: &Value) -> Value {
        let limit = q["limit"].as_u64().unwrap_or(100).clamp(1, 200) as usize;
        let mut items=self.results(q, limit).unwrap_or_else(|e|vec![json!({
            "id":"help","title":e,"subtitle":self.tr("便携版可在插件设置中指定 tessoa.exe","Choose tessoa.exe in plugin settings for portable installations"),
            "open":{"url":"winshun:settings"},"icon":"icon.png"})]);
        items.truncate(limit);
        json!({"items":items,"cache":0,"rerun":0})
    }

    fn navigate(&self, path: &str, reveal: bool, tab: Option<&Tab>) -> Result<Value, String> {
        let exe = platform::prepare(path, reveal, tab, &self.exe)?;
        // 由 Win顺 启动，Tessoa 的生命周期不受插件宿主的 Job Object 限制。
        Ok(json!({"type":"open","path":exe,"args":arguments(path,reveal,tab)}))
    }

    fn effect(&self, a: &Value) -> Result<Value, String> {
        let command = text(a, "command");
        let action = text(a, "action");
        let item = &a["item"];
        let id = text(item, "id");
        let data = &item["data"];
        let invalid = self.tr(
            "请重新选择一项有效的结果",
            "Please select a valid result again",
        );
        if action == "files" && text(a, "trigger") == "files" {
            let files = a["files"].as_array().ok_or(invalid)?;
            if files.len() != 1 {
                return Err(invalid.into());
            }
            let path = files[0].as_str().ok_or(invalid)?;
            let reveal = match command {
                "reveal" | "reveal_here" => true,
                "open" | "open_here" => false,
                _ => return Err(invalid.into()),
            };
            let target = command
                .ends_with("_here")
                .then(platform::current)
                .transpose()?;
            return self.navigate(path, reveal, target.as_ref());
        }
        if command == "setup"
            && matches!(id, "open" | "reveal")
            && matches!(action, "copy" | "default")
        {
            let exe = platform::program(None, &self.exe)?;
            return Ok(json!({"type":"copy","text":setup_line(&exe,id=="reveal")}));
        }
        if command != "tabs" {
            return Err(invalid.into());
        }
        if id == "path" && matches!(action, "open" | "default" | "here") {
            let path = text(data, "path");
            if !platform::valid_path(path) {
                return Err(invalid.into());
            }
            let target = (action == "here").then(platform::current).transpose()?;
            return self.navigate(path, !Path::new(path).is_dir(), target.as_ref());
        }
        let tab = decode_tab(data).ok_or(invalid)?;
        match action {
            "switch" | "default" => self.navigate(&tab.path, false, Some(&tab)),
            "copy" if platform::valid_path(&tab.path) => Ok(json!({"type":"copy","text":tab.path})),
            _ => Err(invalid.into()),
        }
    }

    pub fn action(&self, a: &Value) -> Value {
        match self.effect(a) {
            Ok(effect) => json!({"effects":[effect,{"type":"hide"}]}),
            Err(e) => json!({"effects":[{"type":"notify","text":e},{"type":"keep"}]}),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tab(id: u64, state: char, path: &str) -> Tab {
        Tab {
            hwnd: 12,
            pid: 300,
            id,
            state,
            path: path.to_owned(),
        }
    }

    #[test]
    fn same_directory_two_tabs_keep_identity() {
        let t = tab(u64::MAX, 'v', r"D:\项目 甲\Repo");
        let items = Plugin::default().tab_items(&[t.clone(), tab(3, 'b', &t.path)], "REPO 项目", 3);
        assert_eq!(items.len(), 2);
        assert_ne!(items[0]["id"], items[1]["id"]);
        assert_eq!(decode_tab(&items[0]["data"]).unwrap().id, u64::MAX);
        assert_eq!(items[1]["copy"], t.path);
    }

    #[test]
    fn arguments_quote_whole_switch_and_root() {
        assert_eq!(arguments("C:\\", false, None), "\"--open-window=C:\\\\\"");
        assert_eq!(
            arguments(
                r"\\nas\中文 文件\a&b.txt",
                true,
                Some(&tab(45, 'c', r"D:\旧"))
            ),
            "\"--reveal-window=\\\\nas\\中文 文件\\a&b.txt\" --in-tab=12:45"
        );
        assert_eq!(
            setup_line(r"C:\App Name\tessoa.exe", true),
            "\"C:\\App Name\\tessoa.exe\" --reveal-window={path}"
        );
    }

    #[test]
    fn paste_cannot_add_a_switch() {
        assert_eq!(pasted("\"D:\\我的 资料\"").unwrap(), r"D:\我的 资料");
        for input in [
            "name",
            r"\\.\C:",
            "D:\\a\" --in-tab=1",
            "file:///C:/a",
            "C:\\x\nfoo",
        ] {
            assert!(pasted(input).is_none());
        }
    }

    #[test]
    fn reject_unsupported_or_multiple_actions() {
        let p = Plugin::default();
        for a in [
            json!({"command":"unknown","files":["C:\\"],"trigger":"files","action":"files"}),
            json!({"command":"open","files":["C:\\","D:\\"],"trigger":"files","action":"files"}),
            json!({"command":"tabs","action":"switch","item":{}}),
        ] {
            assert_eq!(p.action(&a)["effects"][0]["type"], "notify");
        }
    }
}
