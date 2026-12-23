use rust_i18n::t;
use yew::prelude::*;

use crate::components::{
    ambrosia_gold::AmbrosiaGold, characteristics::Characteristics, culinary::Culinary,
    footer::Footer, hero::Hero, mythology::Mythology, navbar::Navbar, nutrition::Nutrition,
    origin::Origin, parentage::Parentage, regions::Regions, series::Series, timeline::Timeline,
};
use crate::i18n::{find_language, I18nContext, DEFAULT_LOCALE};

const LOCALE_STORAGE_KEY: &str = "ambrosia-lang";

pub struct App {
    locale: String,
}

impl Component for App {
    type Message = Msg;
    type Properties = ();

    fn create(_ctx: &Context<Self>) -> Self {
        let locale = Self::load_saved_locale();
        Self::apply_locale(&locale);
        Self { locale }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::SetLocale(lang) => {
                if find_language(&lang).is_none() || lang == self.locale {
                    return false;
                }
                Self::apply_locale(&lang);
                Self::save_locale(&lang);
                self.locale = lang;
                true
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let setter = ctx.link().callback(Msg::SetLocale);
        let i18n_ctx = I18nContext::new(self.locale.clone(), setter);

        html! {
            <ContextProvider<I18nContext> context={i18n_ctx}>
                <a href="#article-content" class="skip-link">{ t!("a11y.skip") }</a>
                <Navbar />
                <main id="article-content">
                    <Hero />
                    <Origin />
                    <Timeline />
                    <AmbrosiaGold />
                    <Characteristics />
                    <Nutrition />
                    <Culinary />
                    <Mythology />
                    <Parentage />
                    <Regions />
                    <Series />
                </main>
                <Footer />
            </ContextProvider<I18nContext>>
        }
    }
}

impl App {
    fn load_saved_locale() -> String {
        Self::storage()
            .and_then(|storage| storage.get_item(LOCALE_STORAGE_KEY).ok().flatten())
            .filter(|lang| find_language(lang).is_some())
            .unwrap_or_else(|| DEFAULT_LOCALE.to_string())
    }

    fn save_locale(lang: &str) {
        if let Some(storage) = Self::storage() {
            let _ = storage.set_item(LOCALE_STORAGE_KEY, lang);
        }
    }

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    /// Switches the translations and tells the browser which language and direction to use.
    fn apply_locale(lang: &str) {
        rust_i18n::set_locale(lang);
        let root = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element());
        if let (Some(root), Some(language)) = (root, find_language(lang)) {
            let _ = root.set_attribute("lang", language.code);
            let _ = root.set_attribute("dir", language.direction);
        }
    }
}

pub enum Msg {
    SetLocale(String),
}
