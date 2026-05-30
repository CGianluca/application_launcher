
use gtk::{CssProvider, Application, ApplicationWindow, Box as GBox, Button, FlowBox, PolicyType, 
    ScrolledWindow, SelectionMode, gio, glib, prelude::*, gdk, Image, Label, StackSwitcher, Stack, Orientation};

pub mod utility {

    use gtk::prelude::AppInfoExt;
    use gtk::prelude::ButtonExt;
    use gtk::prelude::BoxExt;
    use gtk::prelude::WidgetExt;

    // const ICON_SIZE : i32 = 80;

    pub fn make_icon_image(app: &super::gio::AppInfo, settings: &crate::Settings) -> super::Image {
        let img = super::Image::new();
        img.set_pixel_size(settings.icon_size);
        let icon = app.icon()
            .and_then(|ic| {
                let display = super::gdk::Display::default()?;
                let theme = gtk::IconTheme::for_display(&display);
                Some(theme.lookup_by_gicon(
                    &ic,
                    settings.icon_size,
                    1,
                    gtk::TextDirection::None,
                    gtk::IconLookupFlags::PRELOAD,
                ))
            });
        
        match icon {
            Some(p) => img.set_paintable(Some(&p)),
            None => img.set_icon_name(Some("application-x-executable")),
        }

        img
    }
    
    pub fn make_button(app: &super::gio::AppInfo, settings: &crate::Settings) -> super::Button {

        let name: String; 
        if app.name().len() < 14 {
            name = app.name().to_string();
        } else {
            name = app.name().chars().take(11).collect::<String>() + "...";
        };

        let btn: super::Button = super::Button::new();
        let inner: super::GBox = super::GBox::new(gtk::Orientation::Vertical, 0);
        let lbl: super::Label = super::Label::new(Some(&name));
        
        btn.add_css_class("app-button");
        // lbl.add_css_class("app-label");
        
        {
            let app_brw = app.clone();
            btn.connect_clicked(move |_| {
                if let Err(err) = app_brw.launch( &[], None::<&super::gio::AppLaunchContext>){
                   eprintln!("Error while launching the application : {}", err); 
                };
            });
        }
        
        inner.append(&make_icon_image(app, &settings));
        inner.append(&lbl);
        
        btn.set_child(Some(&inner));
        return btn;    
    }

    pub fn make_flow() -> super::FlowBox {
        let flow = super::FlowBox::new();
        flow.set_selection_mode(super::SelectionMode::None);
        // flow.set_max_children_per_line(4);
        // flow.set_min_children_per_line(1);
        flow.set_row_spacing(6);
        flow.set_column_spacing(6);
        flow.set_homogeneous(true);
        return flow
    }

    pub fn is_pinned(app: &super::gio::AppInfo, settings: &crate::Settings) -> bool{
        
/*         let arr= 
        [
            "Opera",
            "Thunderbird Mail",
            "Visual Studio Code"
        ];
 */
        let list : Vec<String> = settings.favourites.iter().map(|a| a.to_string()).collect();
        return list.iter().any(|b| *b == app.name().to_string());
    }
}

pub struct App{
    app: Application,
    _name: String,
    _settings: crate::Settings,
}

impl App {

    pub fn new(name: &str, settings: crate::Settings) -> Self {
        let s = App{
            app: Application::builder().application_id(name).build(),
            _name: name.to_string(),
            _settings: settings,
        }; 

        {
            let sc = s._settings.clone();
        
            s.app.connect_activate( move |app| {
                App::build_window(app, &sc);
            });
        }
        s
    }

    fn build_window(app: &Application, settings: &crate::Settings) {
        let provider = CssProvider::new();
        //provider.load_from_data(CSS);
        provider.load_from_path("src/style.css");
        gtk::style_context_add_provider_for_display(
            &gdk::Display::default().expect("no display"),
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        
        let window = ApplicationWindow::builder()
            .application(app)
            .default_width(320)
            .default_height(200)
            .title(settings.name.to_string())
            .build();

        window.set_decorated(false); // optional
        // window.set_opacity(0.9);     // global opacity

        let mut all_apps: Vec<gio::AppInfo> = gio::AppInfo::all()
            .into_iter()
            .filter(|a| a.should_show())
            .collect();
        all_apps.sort_by(|a, b| a.name().to_lowercase().cmp(&b.name().to_lowercase()));

        let flow_all: FlowBox = utility::make_flow();
        let scroll_all = ScrolledWindow::new();
        scroll_all.set_policy(PolicyType::Never, PolicyType::Automatic);
        scroll_all.set_vexpand(true);
        all_apps.iter().for_each(|app| flow_all.insert(&utility::make_button(app,settings), -1));
        scroll_all.set_child(Some(&flow_all));
        
        let filtered_apps : Vec<&gio::AppInfo> = all_apps.iter().filter(|a| utility::is_pinned(a, settings)).collect();
        let flow_favourites: FlowBox = utility::make_flow();
        filtered_apps.iter().for_each(|app| flow_favourites.insert(&utility::make_button(app, settings), -1));
        let favourites_box: GBox = GBox::new(Orientation::Vertical, 0);
        let f_dummy_box: GBox = GBox::new(Orientation::Vertical, 0);
        favourites_box.append(&flow_favourites);
        favourites_box.append(&f_dummy_box);
        
        let sw = StackSwitcher::new();
        let page_stack = Stack::new();
        
        page_stack.add_titled(&favourites_box, Some("Favourites"), "Favourites");
        page_stack.add_titled(&scroll_all, Some("All apps"), "All apps");
        sw.set_stack(Some(&page_stack));
        
        let vbox = GBox::new(Orientation::Vertical, 0);
        vbox.append(&sw);
        vbox.append(&page_stack);
        window.set_child(Some(&vbox));

        // Show the window.
        window.present()
    }
    
    pub fn run(&self) ->glib::ExitCode {
        self.app.run()
    }

}
