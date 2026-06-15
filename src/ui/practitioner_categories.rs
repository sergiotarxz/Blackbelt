pub mod declare;

use std::sync::{Arc,Mutex};
use adw::prelude::*;

#[derive(Clone)]
pub struct PractitionerCategories {
    app: Arc<Mutex<crate::ui::main::App>>,
    back_button: Option<gtk::Button>,
}

impl PractitionerCategories {
    pub fn new(app: Arc<Mutex<crate::ui::main::App>>) -> Self {
        return Self { app: app.clone(), back_button: None };
    }
    pub fn show(&mut self) {
        let scroll = gtk::ScrolledWindow::new();
        let ui_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let header_box = adw::HeaderBar::new();
        ui_box.append(&header_box);
        header_box.pack_start(&self.back_button().clone());
        header_box.pack_start(&self.create_create_btn());
        let db = {
            let app = self.app.lock().unwrap();
            app.db.clone()
        };
        let mut declarator = crate::backend::practitioner_category_declarator::Declarator::new(db);
        let categories = declarator.list(0, 100);
        if let Ok(categories) = categories {
            ui_box.append(&self.create_categories_group(categories));
        }
        scroll.set_child(Some(&ui_box));
        let app = self.app.lock().unwrap();
        app.overlay().set_content(Some(&scroll));
    }

    fn create_create_btn(&mut self) -> gtk::Button {
        let button_create_new = gtk::Button::from_icon_name("folder-new-symbolic");
        {
            let app = self.app.clone();
            button_create_new.connect_clicked(move |_t| {
                let app = app.clone();
                let mut dialog = crate::ui::practitioner_categories::declare::Declare::new(app);
                dialog.show();
            });
        }
        button_create_new.set_vexpand(false);
        button_create_new.add_css_class("flat");
        button_create_new.set_halign(gtk::Align::Start);
        button_create_new.set_size_request(32, 32);
        return button_create_new;
    }
    
    fn create_categories_group(&mut self, categories: Vec<crate::backend::practitioner_category_declarator::entities::category::Category>) -> adw::PreferencesPage {
        let list_box = adw::PreferencesPage::new();
        list_box.set_hexpand(true);
        let group = adw::PreferencesGroup::new();
        for category in categories.iter() {
            self.create_category_row(&group, &category);
        }
        list_box.add(&group);
        return list_box;
    }

    fn create_category_row(&mut self, group: &adw::PreferencesGroup, category: &crate::backend::practitioner_category_declarator::entities::category::Category) {
        let category_row = adw::ActionRow::new();
        category_row.set_hexpand(true);
        let delete_btn = gtk::Button::from_icon_name("user-trash-symbolic");
        {
            let app = self.app.clone();
            let category = category.clone();
            let self_copy = self.clone();
            delete_btn.connect_clicked(move |_t| {
                let category = category.clone();
                let app = app.clone();
                let window = {
                    let app = app.lock().unwrap();
                    app.window()
                };
                let self_copy = self_copy.clone();
                let app_copy = app.clone();
                app.lock().unwrap().open_discard_work_dialog(&window, move || {
                    let mut self_copy = self_copy.clone();
                    self_copy.on_delete(app_copy.clone(), &category);
                });
            });
        }
        delete_btn.add_css_class("flat");
        category_row.set_title(&category.name);
        let edit_btn = gtk::Button::from_icon_name("document-edit-symbolic");
        {
            let category = category.clone();
            let app = self.app.clone();
            edit_btn.connect_clicked(move |_t| {
                let mut dialog = crate::ui::practitioner_categories::declare::Declare::from_category(app.clone(), category.clone());
                dialog.show();
            });
        }
        edit_btn.add_css_class("flat");
        category_row.add_suffix(&edit_btn);
        category_row.add_suffix(&delete_btn);
        group.add(&category_row);
    }
            
    fn on_delete(&mut self, app: Arc<Mutex<crate::ui::main::App>>, category: &crate::backend::practitioner_category_declarator::entities::category::Category) {
        {
            let app = app.lock().unwrap();
            let db_clone = app.db.clone();
            let mut declarator = crate::backend::practitioner_category_declarator::Declarator::new(db_clone);
            declarator.delete(category).unwrap();
        }
        self.show();
    }

    fn back_button(&mut self) -> gtk::Button {
        if let None = self.back_button {
            let button = gtk::Button::from_icon_name("open-menu-symbolic");
            self.back_button = Some(button)
        }
        let button = self.back_button.clone();
        let button = button.expect("");
        {
            let app = self.app.clone();
            button.connect_clicked(move |t| {
                let app = app.lock().unwrap();
                if let Some(back_button_callback) = app.back_button_callback.clone() {
                    back_button_callback(t);
                }
            });
        }
        let app = self.app.lock().unwrap();
        let breakpoint = &app.breakpoint_small_window.as_ref().expect("");
        breakpoint.add_setter(&button, "visible", Some(&glib::Value::from(false)));
        return button.clone();
    }
}
