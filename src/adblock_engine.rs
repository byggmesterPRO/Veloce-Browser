use std::collections::VecDeque;

use adblock::Engine;
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;

const BASE_AD_RULES: &str = r#"
! Core Ad Networks
||doubleclick.net^
||googlesyndication.com^
||googleadservices.com^
||adservice.google.com^
||pagead2.googlesyndication.com^
||ads.pubmatic.com^
||adnxs.com^
||rubiconproject.com^
||openx.net^
||criteo.com^
||criteo.net^
||taboola.com^
||outbrain.com^
||mgid.com^
||revcontent.com^
||media.net^
||amazon-adsystem.com^
||ads.yahoo.com^
||advertising.com^
||adroll.com^
||bidswitch.net^
||casalemedia.com^
||indexww.com^
||smartadserver.com^
||yieldmo.com^
||sharethrough.com^
||triplelift.com^
||sovrn.com^
||lijit.com^
||teads.tv^
||zemanta.com^
||popads.net^
||popcash.net^
||propellerads.com^
||exoclick.com^
||juicyads.com^
||trafficjunky.net^
||ads-twitter.com^
||static.ads-twitter.com^
||ads.linkedin.com^
||ads.pinterest.com^
||ads.reddit.com^
||events.redditmedia.com^
||ad.doubleclick.net^
||youtube.com/api/stats/ads$xmlhttprequest
||youtube.com/pagead/
||youtube.com/ptracking
||googlevideo.com/ptracking
"#;

const BASE_TRACKER_RULES: &str = r#"
! Core Analytics, Beacons & Telemetry Trackers
||google-analytics.com^
||googletagmanager.com^
||analytics.google.com^
||connect.facebook.net/signals/
||pixel.facebook.com^
||an.facebook.com^
||bat.bing.com^
||clarity.ms^
||hotjar.com^
||fullstory.com^
||mixpanel.com^
||amplitude.com^
||segment.io^
||segment.com^
||cdn.segment.com^
||heapanalytics.com^
||kissmetrics.com^
||crazyegg.com^
||mouseflow.com^
||quantserve.com^
||scorecardresearch.com^
||imrworldwide.com^
||omtrdc.net^
||2o7.net^
||demdex.net^
||krxd.net^
||bluekai.com^
||rlcdn.com^
||tapad.com^
||appsflyer.com^
||adjust.com^
||branch.io^
||bugsnag.com^
||sentry-cdn.com^$third-party
||browser-intake-datadoghq.com^
||nr-data.net^
||newrelic.com^$third-party
||logrocket.com^
||posthog.com^$third-party
||tiktok.com/i18n/pixel/
||analytics.tiktok.com^
||px.ads.linkedin.com^
||snap.licdn.com^
||tr.snapchat.com^
||sc-static.net/scevent.min.js
"#;

#[derive(Debug, Clone)]
pub struct BlockedEvent {
    pub url: String,
    pub host: String,
    pub source_host: String,
    pub resource_type: String,
}

pub struct AdBlocker {
    engine: Engine,
    pub ads_enabled: bool,
    pub trackers_enabled: bool,
    pub blocked_total: u64,
    pub recent: VecDeque<BlockedEvent>,
}

impl AdBlocker {
    pub fn new(ads_enabled: bool, trackers_enabled: bool, custom_rules: &str) -> Self {
        let engine = Self::build_engine(ads_enabled, trackers_enabled, custom_rules);
        Self {
            engine,
            ads_enabled,
            trackers_enabled,
            blocked_total: 0,
            recent: VecDeque::with_capacity(80),
        }
    }

    pub fn rebuild(&mut self, ads_enabled: bool, trackers_enabled: bool, custom_rules: &str) {
        self.ads_enabled = ads_enabled;
        self.trackers_enabled = trackers_enabled;
        self.engine = Self::build_engine(ads_enabled, trackers_enabled, custom_rules);
    }

    fn build_engine(ads_enabled: bool, trackers_enabled: bool, custom_rules: &str) -> Engine {
        let mut filter_set = FilterSet::new(false);
        if ads_enabled {
            filter_set.add_filter_list(BASE_AD_RULES.to_string(), ParseOptions::default());
        }
        if trackers_enabled {
            filter_set.add_filter_list(BASE_TRACKER_RULES.to_string(), ParseOptions::default());
        }
        if !custom_rules.trim().is_empty() {
            filter_set.add_filter_list(custom_rules.to_string(), ParseOptions::default());
        }
        Engine::new_with_filter_set(filter_set)
    }

    pub fn should_block(&mut self, url: &str, source_url: &str, resource_type: &str) -> bool {
        if !self.ads_enabled && !self.trackers_enabled {
            return false;
        }
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return false;
        }
        let Ok(req) = Request::new(url, source_url, resource_type, "GET") else {
            return false;
        };
        let res = self.engine.check_network_request(&req);
        if res.should_block() {
            self.blocked_total = self.blocked_total.saturating_add(1);
            let host = url::Url::parse(url)
                .ok()
                .and_then(|u| u.host_str().map(str::to_string))
                .unwrap_or_else(|| url.to_string());
            let source_host = url::Url::parse(source_url)
                .ok()
                .and_then(|u| u.host_str().map(str::to_string))
                .unwrap_or_default();
            if self.recent.len() >= 80 {
                self.recent.pop_back();
            }
            self.recent.push_front(BlockedEvent {
                url: url.to_string(),
                host,
                source_host,
                resource_type: resource_type.to_string(),
            });
            return true;
        }
        false
    }
}

const TRACKING_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "utm_id",
    "fbclid",
    "gclid",
    "dclid",
    "msclkid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "si",
    "yclid",
    "_hsenc",
    "_hsmi",
];

pub fn strip_tracking_query_params(raw_url: &str) -> String {
    let Ok(mut parsed) = url::Url::parse(raw_url) else {
        return raw_url.to_string();
    };
    if parsed.query().is_none() {
        return raw_url.to_string();
    }
    let kept: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(k, _)| !TRACKING_PARAMS.iter().any(|p| p.eq_ignore_ascii_case(k)))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    if kept.len() == parsed.query_pairs().count() {
        return raw_url.to_string();
    }
    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let mut pairs = parsed.query_pairs_mut();
        pairs.clear();
        for (k, v) in &kept {
            pairs.append_pair(k, v);
        }
    }
    parsed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known_ads_and_trackers() {
        let mut ab = AdBlocker::new(true, true, "");
        assert!(ab.should_block(
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "https://example.com/",
            "script"
        ));
        assert!(ab.should_block(
            "https://www.google-analytics.com/analytics.js",
            "https://example.com/",
            "script"
        ));
        assert!(!ab.should_block(
            "https://cdn.example.com/app.js",
            "https://example.com/",
            "script"
        ));
        assert_eq!(ab.blocked_total, 2);
    }

    #[test]
    fn custom_exception_overrides_block() {
        let mut ab = AdBlocker::new(true, true, "@@||google-analytics.com^");
        assert!(!ab.should_block(
            "https://www.google-analytics.com/analytics.js",
            "https://example.com/",
            "script"
        ));
    }

    #[test]
    fn strips_tracking_params_cleanly() {
        let clean = strip_tracking_query_params(
            "https://example.com/article?id=42&utm_source=twitter&fbclid=12345",
        );
        assert_eq!(clean, "https://example.com/article?id=42");
        assert_eq!(
            strip_tracking_query_params("https://example.com/page?utm_medium=email"),
            "https://example.com/page"
        );
    }
}
