use adw::prelude::*;
use std::sync::{Arc,Mutex};

pub struct Declare {
    app: Arc<Mutex<crate::ui::main::App>>,
    category_to_edit: Option<crate::backend::practitioner_category_declarator::entities::category::Category>,
}

impl Declare {
    pub fn new(app: Arc<Mutex<crate::ui::main::App>>) -> Self {
        return Self { app: app.clone(), category_to_edit: None };
    }

    pub fn from_category(app: Arc<Mutex<crate::ui::main::App>>,
            category_to_edit: crate::backend::practitioner_category_declarator::entities::category::Category) -> Self {
        return Self { app: app.clone(), category_to_edit: Some(category_to_edit) };
    }
    pub fn show(&mut self) {
        let dialog = adw::Dialog::new();
        dialog.set_content_width(500);
        dialog.set_content_height(500);
        dialog.set_can_close(false);
        let cancel_btn = gtk::Button::with_label("Cancel");
        cancel_btn.add_css_class("destructive-action");
        {
            let dialog = dialog.clone();
            cancel_btn.connect_clicked(move |_t| {
                dialog.close();
            });
        }
        let create_btn = gtk::Button::with_label("Create");
        create_btn.add_css_class("suggested-action");
        let app = self.app.lock().unwrap();
        let header_bar = adw::HeaderBar::new();
        let toolbar = adw::ToolbarView::new();
        header_bar.pack_start(&cancel_btn);
        header_bar.pack_end(&create_btn);
        let page = adw::PreferencesPage::new();
        let group = adw::PreferencesGroup::new();
        let category_name_input = adw::EntryRow::new();
        if let Some(category_to_edit) = self.category_to_edit.clone() {
            category_name_input.set_text(&category_to_edit.name.clone());
        }
        category_name_input.set_title("Category name");
        group.add(&category_name_input);
        page.add(&group);
        toolbar.add_top_bar(&header_bar);
        toolbar.set_content(Some(&page));
        dialog.set_child(Some(&toolbar));
        dialog.present(Some(&app.window()));
        {
            let category_name_input = category_name_input.clone();
            let dialog = dialog.clone();
            let app_cloned = self.app.clone();
            let category_to_edit = self.category_to_edit.clone();
            create_btn.connect_clicked(move |_t| {
                let category_name = category_name_input.text().as_str().to_string();
                let db = crate::db::connect();
                let mut declarator = crate::backend::practitioner_category_declarator::Declarator::new(db);
                let declaration_result = {
                    if let Some(mut category_to_edit) = category_to_edit.clone() {
                        category_to_edit.name = category_name;
                        declarator.modify(&category_to_edit)
                    } else {
                        declarator.declare(category_name)
                    }
                };
                if let Err(mut error) = declaration_result {
                    if error.contains("UNIQUE") {
                        error = "Category name already exists".to_owned();
                    }
                    let alert = adw::AlertDialog::new(
                        Some("Failed to create category"),
                        Some(&error),
                    );

                    alert.add_response("ok", "OK");
                    alert.set_default_response(Some("ok"));

                    alert.present(Some(&dialog));
                    {
                        let alert_cloned = alert.clone();
                        alert.connect_response(None, move |_, _response| {
                            alert_cloned.close();
                        });
                    }
                    return;
                }
                let mut practitioner_categories_ui = crate::ui::practitioner_categories::PractitionerCategories::new(app_cloned.clone());
                practitioner_categories_ui.show();
                dialog.set_can_close(true);
                dialog.close();
            });
        }

        {
            let app = self.app.clone();
            dialog.connect_close_attempt(move |dialog| {
                let dialog_clone = dialog.clone();
                let app = app.lock().unwrap();
                app.open_discard_work_dialog(dialog, move || {
                    dialog_clone.set_can_close(true);
                    dialog_clone.close();
                });
//                let confirm = adw::AlertDialog::new(
//                    Some("Discard changes?"),
//                    Some("If you close this, your changes will be lost."),
//                );
//
//                confirm.add_response("cancel", "Cancel");
//                confirm.add_response("discard", "Discard");
//                confirm.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
//
//                confirm.set_default_response(Some("cancel"));
//                confirm.set_close_response("cancel");
//
//                let dialog_clone = dialog.clone();
//
//                confirm.connect_response(None, move |_, response| {
//                    if response == "discard" {
//                        dialog_clone.set_can_close(true);
//                        dialog_clone.close();
//                    }
//                });
//
//                confirm.present(Some(dialog));
            });
        }
    }
}
