use std::sync::{Arc,Mutex};
use adw::prelude::*;

use adw::{ActionRow, Application, ApplicationWindow, HeaderBar, Clamp};
use gtk::{Box, ListBox, Orientation, SelectionMode};

pub struct App {
    window: adw::ApplicationWindow,
    overlay: adw::OverlaySplitView,
    pub breakpoint_small_window: Option<adw::Breakpoint>,
    pub breakpoint_big_window: Option<adw::Breakpoint>,
    pub back_button_callback: Option<Arc<std::boxed::Box<dyn Fn(&gtk::Button)>>>,
    pub db: Arc<Mutex<diesel::sqlite::SqliteConnection>>,
}

impl App {
    pub fn new(window: adw::ApplicationWindow, overlay: adw::OverlaySplitView) -> Arc<Mutex<Self>> {
        let db = crate::db::connect();
        return Arc::new(Mutex::new(Self { window, overlay, breakpoint_small_window: None, breakpoint_big_window: None, back_button_callback: None, db }));
    }

    pub fn overlay(&self) -> adw::OverlaySplitView {
        return self.overlay.clone();
    }
    pub fn window(&self) -> adw::ApplicationWindow {
        return self.window.clone();
    }

    pub fn open_discard_work_dialog<T: adw::prelude::IsA<gtk::Widget>, F: Fn() + 'static>(&self, target: &T, fun: F) {
        let confirm = adw::AlertDialog::new(
            Some("Discard changes?"),
            Some("If you close this, your changes will be lost."),
        );

        confirm.add_response("cancel", "Cancel");
        confirm.add_response("discard", "Discard");
        confirm.set_response_appearance("discard", adw::ResponseAppearance::Destructive);

        confirm.set_default_response(Some("cancel"));
        confirm.set_close_response("cancel");

        {
            confirm.connect_response(None, move |_, response| {
                if response == "discard" {
                    fun();
                }
            });
        }

        confirm.present(Some(target));
    }
}

pub fn main() {
//    let db = crate::db::connect();
//    let mut practicioner_category_declarator = crate::backend::practitioner_category_declarator::Declarator::new(db);
//    let list = practicioner_category_declarator.list(0, 100);
//    if let Err(error) = list {
//        panic!("ID {}", error);
//    }
//    let list = list.unwrap();
//    for category in list.into_iter() {
//        panic!("{}", category.name);
//    }
    let application = Application::builder()
        .application_id("me.sergiotarxz.blackbelt")
        .build();

    application.connect_activate(|application| {
        connect_activate_app(application.clone());
    });

    application.run();
}

pub fn connect_activate_app(application: adw::Application) {
        // ActionRows are only available in Adwaita
        let clamp = Clamp::new();
        clamp.set_maximum_size(600);
        let row = ActionRow::builder()
            .activatable(true)
            .title("Click me")
            .build();
        row.connect_activated(|_| {
            eprintln!("Clicked!");
        });

        let list = ListBox::builder()
            .margin_top(32)
            .margin_end(32)
            .margin_bottom(32)
            .margin_start(32)
            .selection_mode(SelectionMode::None)
            // makes the list look nicer
            .css_classes(vec![String::from("boxed-list")])
            .build();
        list.append(&row);

        // Combine the content in a box
        let overlay = adw::OverlaySplitView::new();
        overlay.set_collapsed(true);
        overlay.set_max_sidebar_width(600.0);
        let content = Box::new(Orientation::Vertical, 0);
        overlay.set_content(Some(&content));
        let header_bar = HeaderBar::new();
        let back_button = gtk::Button::from_icon_name("open-menu-symbolic");
        header_bar.pack_start(&back_button);
        content.append(&header_bar);

        clamp.set_child(Some(&list));
        content.append(&clamp);

        let window = ApplicationWindow::builder()
            .application(&application)
            .title("Blackbelt")
            .default_width(1000)
            .default_height(800)
            // add content to window
            .content(&overlay)
            .build();
        let app = App::new(window.clone(), overlay.clone());
        {
            let overlay = overlay.clone();
            let app = app.clone();
            let mut app = app.lock().unwrap();
            app.back_button_callback = Some(Arc::new(std::boxed::Box::new(move |_x| {
                overlay.set_show_sidebar(true);
            })));
        }
        {
            let app = app.clone();
            back_button.connect_clicked(move |t| {
                let app = app.lock().unwrap();
                if let Some(back_button_callback) = app.back_button_callback.clone() {
                    back_button_callback(t);
                }
            });
        }
        let sidebar = crate::ui::sidebar::Sidebar::new(overlay.clone());
        {
            let app = app.clone();
            let sidebar = sidebar.clone();
            let mut sidebar = sidebar.lock().unwrap();
            sidebar.append_section("Your dojo");
            sidebar.append("Practicioner categories", "org.gnome.Settings-applications-symbolic", move || {
                let mut practitioner_categories_ui = crate::ui::practitioner_categories::PractitionerCategories::new(app.clone());
                practitioner_categories_ui.show();
            });
        }

        let header_bar_menu = append_sidebar(&overlay, sidebar.clone());
        {
            let mut app = app.lock().unwrap();
            app.breakpoint_big_window = Some(big_window_breakpoint(&window, &back_button));
            app.breakpoint_small_window = Some(small_window_breakpoin(&window, &back_button, &overlay, &header_bar_menu));
        }
        window.present();
}

pub fn append_sidebar(overlay: &adw::OverlaySplitView, sidebar: Arc<Mutex<crate::ui::sidebar::Sidebar>>) 
    -> adw::HeaderBar {
    let header_bar_menu = HeaderBar::new();
    let sidebar = sidebar.lock().unwrap();
    let sidebar_box = gtk::Box::new(Orientation::Vertical, 0);
    let back_button = gtk::Button::from_icon_name("go-previous-symbolic");
    {
        let overlay = overlay.clone();
        back_button.connect_clicked(move |_x| {
            overlay.set_show_sidebar(false);
        });
    }
    header_bar_menu.pack_start(&back_button);
    sidebar_box.append(&header_bar_menu);
    sidebar_box.append(&sidebar.retrieve());
    overlay.set_sidebar(Some(&sidebar_box));
    return header_bar_menu;
}

pub fn small_window_breakpoin(window: &adw::ApplicationWindow, back_button: &gtk::Button, overlay: &adw::OverlaySplitView, header_bar_menu: &adw::HeaderBar) -> adw::Breakpoint {
    let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(adw::BreakpointConditionLengthType::MinWidth, 500.0, adw::LengthUnit::Px));
    breakpoint.add_setter(back_button, "visible", Some(&glib::Value::from(false)));
    breakpoint.add_setter(overlay, "collapsed", Some(&glib::Value::from(false)));
    breakpoint.add_setter(header_bar_menu, "visible", Some(&glib::Value::from(false)));
    window.add_breakpoint(breakpoint.clone());
    return breakpoint;
}

pub fn big_window_breakpoint(window: &adw::ApplicationWindow, back_button: &gtk::Button) -> adw::Breakpoint {
    let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(adw::BreakpointConditionLengthType::MaxWidth, 500.0, adw::LengthUnit::Px));
    breakpoint.add_setter(back_button, "visible", Some(&glib::Value::from(true)));
    window.add_breakpoint(breakpoint.clone());
    return breakpoint;
}
