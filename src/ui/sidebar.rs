use std::sync::{Arc,Mutex};
use adw::prelude::SidebarItemExt;


pub struct Sidebar {
    sidebar: adw::Sidebar, 
    sidebar_last_section: Option<adw::SidebarSection>,
    callbacks: Arc<Mutex<Vec<Box<dyn Fn(&adw::SidebarItem) -> bool>>>>,
    overlay: adw::OverlaySplitView,
}

impl Sidebar {
    pub fn new(overlay: adw::OverlaySplitView) -> Arc<Mutex<Sidebar>> {
        let sidebar = adw::Sidebar::new();
        let self_obj =  Arc::new(Mutex::new(Sidebar { sidebar: sidebar.clone(), callbacks: Arc::new(Mutex::new(Vec::new())), sidebar_last_section: None, overlay, }));
        {
            let self_obj = self_obj.clone();
            let self_obj = self_obj.lock().unwrap();
            let sidebar = self_obj.sidebar.clone();
            let callbacks = self_obj.callbacks.clone();
            sidebar.connect_activated(move |sidebar, item| {
                let callbacks = callbacks.lock().unwrap();
                let item = sidebar.item(item).expect("");
                for callback in callbacks.iter() {
                    callback(&item);
                }
            });
        }
        let self_obj = self_obj.clone();
        return self_obj;
    }

    pub fn append_section(&mut self, string: &str) {
        let sidebar_section = adw::SidebarSection::new();
        sidebar_section.set_title(Some(string));
        self.sidebar_last_section = Some(sidebar_section.clone());
        self.sidebar.append(sidebar_section);
    }
    pub fn append(&mut self, string: &str, icon_name: &str, fun: impl Fn() + 'static)
    {
        let sidebar_item = adw::SidebarItem::new(string);
        sidebar_item.set_icon_name(Some(icon_name));
        let sidebar_section = self.sidebar_last_section.as_ref().expect("No section set yet and tried to append item");
        {
            let sidebar_item = sidebar_item.clone();
            let callbacks = self.callbacks.clone();
            let mut callbacks = callbacks.lock().unwrap();
            let overlay = self.overlay.clone();
            callbacks.push(Box::new(move |item| -> bool {
                if item == &sidebar_item {
                    fun();
                    if overlay.is_collapsed() {
                        overlay.set_show_sidebar(false);
                    }
                    return true;
                }
                return false;
            }));
        }
        sidebar_section.append(sidebar_item);
    }

    pub fn retrieve(&self) -> adw::Sidebar {
        return self.sidebar.clone();
    }
}
