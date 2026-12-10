use anyhow::{Context, Result, anyhow};
use serde_json::{Value, json};
use std::collections::HashMap;

use crate::data::api::client::AHUClient;

// ==================== Centralized Endpoint Registry ====================
// Minor upstream URL/path/header tweaks can be fixed here and shipped via .so hot-update.

pub const OPENAHU_BASE: &str = "https://openahu.org";
pub const OPENAHU_MIRROR_BASE: &str = "https://openahu.muxyang.com";
pub const OPENAHU_SERVER_IP: &str = "152.32.185.207";

pub const JWXT_BASE: &str = "https://jw.ahu.edu.cn";
pub const CAS_BASE: &str = "https://one.ahu.edu.cn";
pub const ADWMH_BASE: &str = "https://adwmh.ahu.edu.cn";
pub const YCARD_BASE: &str = "https://ycard.ahu.edu.cn";
pub const EVALUATION_BASE: &str = "https://jw.ahu.edu.cn/eams5-evaluation-service";
pub const KQCARD_BASE: &str = "https://kqcard.ahu.edu.cn";

pub const NOTICE_JWC_URL: &str = "https://jwc.ahu.edu.cn/10314/list.htm";
pub const NOTICE_GRASCHOOL_URL: &str = "https://graschool.ahu.edu.cn/9577/list.htm";
pub const NOTICE_UNIVERSITY_URL: &str = "https://www.ahu.edu.cn/15046/list.htm";

pub fn endpoints_json() -> String {
    json!({
        "openahu": {
            "base": OPENAHU_BASE,
            "mirrorBase": OPENAHU_MIRROR_BASE,
            "serverIp": OPENAHU_SERVER_IP,
            "checkUpdate": format!("{OPENAHU_BASE}/api/check_update"),
            "checkApkUpdate": format!("{OPENAHU_BASE}/api/check_apk_update"),
            "announcements": format!("{OPENAHU_BASE}/api/announcements"),
            "featureControl": format!("{OPENAHU_BASE}/api/feature_control"),
            "appIntegrity": format!("{OPENAHU_BASE}/api/app_integrity"),
            "grayCheck": format!("{OPENAHU_BASE}/api/gray/check"),
            "earlyAccess": format!("{OPENAHU_BASE}/api/early-access"),
            "schoolCalendars": format!("{OPENAHU_BASE}/api/school_calendars")
        },
        "jwxt": {
            "base": JWXT_BASE,
            "studentInfo": format!("{JWXT_BASE}/student/for-std/student-info"),
            "studentInfoById": format!("{JWXT_BASE}/student/for-std/student-info/info/{{id}}"),
            "gradeSemesterIndex": format!("{JWXT_BASE}/student/for-std/grade/sheet/semester-index/{{id}}"),
            "examInfo": format!("{JWXT_BASE}/student/for-std/exam-arrange/info/{{id}}"),
            "programCompletion": format!("{JWXT_BASE}/student/for-std/program-completion-preview"),
            "programCompletionById": format!("{JWXT_BASE}/student/for-std/program-completion-preview/info/{{id}}"),
            "buildings": format!("{JWXT_BASE}/student/ws/room/get-buildings"),
            "rooms": format!("{JWXT_BASE}/student/ws/room/get-rooms"),
            "freeList": format!("{JWXT_BASE}/student/ws/room-borrow/free-list")
        },
        "evaluation": {
            "base": EVALUATION_BASE,
            "index": format!("{JWXT_BASE}/student/for-std/extra-system/student-summation-forstudent/index"),
            "tokenRenew": format!("{EVALUATION_BASE}/token/renew"),
            "search": format!("{EVALUATION_BASE}/api/v1/for-student/student-summation-forstudent/search"),
            "submit": format!("{EVALUATION_BASE}/api/v1/for-student/student-summation-forstudent/submit")
        },
        "one": {
            "base": CAS_BASE,
            "casLogin": format!("{CAS_BASE}/cas/login"),
            "casDevice": format!("{CAS_BASE}/cas/device"),
            "qinshiInfo": format!("{CAS_BASE}/tp_up/up/subgroup/getQinshiInfo")
        },
        "adwmh": {
            "base": ADWMH_BASE,
            "myapp": format!("{ADWMH_BASE}/commapp/myapp"),
            "schoolbus": format!("{ADWMH_BASE}/schoolbus/all"),
            "lostfoundCampus": format!("{ADWMH_BASE}/lostfound/campus/all"),
            "lostfoundType": format!("{ADWMH_BASE}/lostfound/type/all"),
            "lostfoundAll": format!("{ADWMH_BASE}/lostfound/all"),
            "lostfoundSave": format!("{ADWMH_BASE}/lostfound/saveupdate"),
            "lostfoundDelete": format!("{ADWMH_BASE}/lostfound/delete")
        },
        "ycard": {
            "base": YCARD_BASE,
            "queryCard": format!("{YCARD_BASE}/berserker-app/ykt/tsm/queryCard"),
            "turnover": format!("{YCARD_BASE}/berserker-search/search/personal/turnover"),
            "turnoverCount": format!("{YCARD_BASE}/berserker-search/statistics/turnover/count"),
            "toAppitem": format!("{YCARD_BASE}/charge/feeitem/toAppitem"),
            "singleFeeitem": format!("{YCARD_BASE}/charge/feeitem/singleFeeitem"),
            "thirdOrder": format!("{YCARD_BASE}/charge/order/thirdOrder"),
            "getThirdData": format!("{YCARD_BASE}/charge/feeitem/getThirdData"),
            "rechargeRecord": format!("{YCARD_BASE}/charge/feeitem/getRechargeRecord"),
            "pay": format!("{YCARD_BASE}/blade-pay/pay"),
            "getPayInfo": format!("{YCARD_BASE}/charge/pay/getpayinfo"),
            "currentTime": format!("{YCARD_BASE}/charge/order/getCurrentTime")
        },
        "kqcard": {
            "base": KQCARD_BASE,
            "classWater": format!("{KQCARD_BASE}/attendance-student/classWater/getClassWaterPage")
        },
        "notice": {
            "jwc": NOTICE_JWC_URL,
            "graschool": NOTICE_GRASCHOOL_URL,
            "university": NOTICE_UNIVERSITY_URL
        }
    })
    .to_string()
}

fn json_to_string_map(val: Option<&Value>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(Value::Object(obj)) = val {
        for (k, v) in obj {
            let s = match v {
                Value::String(s) => s.clone(),
                Value::Null => continue,
                other => other.to_string(),
            };
            map.insert(k.clone(), s);
        }
    }
    map
}

/// Unified hot-updatable API dispatcher for campus endpoints.
/// `params_json` supports optional `query`, `form`, `json`, `headers`, `id`, `token`.
pub async fn dispatch_api(client: &AHUClient, endpoint: &str, params_json: &str) -> Result<String> {
    if endpoint == "endpoints.list" {
        return Ok(endpoints_json());
    }

    let params: Value = if params_json.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(params_json).context("invalid params json")?
    };
    let id = params.get("id").and_then(|v| v.as_str()).unwrap_or_default();

    let (method, url): (&str, String) = match endpoint {
        // Ycard
        "ycard.query_card" => ("GET", format!("{YCARD_BASE}/berserker-app/ykt/tsm/queryCard")),
        "ycard.turnover" => ("GET", format!("{YCARD_BASE}/berserker-search/search/personal/turnover")),
        "ycard.turnover_count" => ("GET", format!("{YCARD_BASE}/berserker-search/statistics/turnover/count")),
        "ycard.to_appitem" => ("GET", format!("{YCARD_BASE}/charge/feeitem/toAppitem")),
        "ycard.single_feeitem" => ("GET", format!("{YCARD_BASE}/charge/feeitem/singleFeeitem")),
        "ycard.third_order" => ("POST", format!("{YCARD_BASE}/charge/order/thirdOrder")),
        "ycard.get_third_data" => ("POST", format!("{YCARD_BASE}/charge/feeitem/getThirdData")),
        "ycard.recharge_record" => ("GET", format!("{YCARD_BASE}/charge/feeitem/getRechargeRecord")),
        "ycard.pay" => ("POST", format!("{YCARD_BASE}/blade-pay/pay")),
        "ycard.get_pay_info" => ("GET", format!("{YCARD_BASE}/charge/pay/getpayinfo")),
        "ycard.current_time" => ("GET", format!("{YCARD_BASE}/charge/order/getCurrentTime")),

        // JWXT extras
        "jwxt.student_info" => ("GET", format!("{JWXT_BASE}/student/for-std/student-info")),
        "jwxt.student_info_by_id" => ("GET", format!("{JWXT_BASE}/student/for-std/student-info/info/{id}")),
        "jwxt.grade_semester_index" => ("GET", format!("{JWXT_BASE}/student/for-std/grade/sheet/semester-index/{id}")),
        "jwxt.exam_info" => ("GET", format!("{JWXT_BASE}/student/for-std/exam-arrange/info/{id}")),
        "jwxt.program_completion" => ("GET", format!("{JWXT_BASE}/student/for-std/program-completion-preview")),
        "jwxt.program_completion_by_id" => ("GET", format!("{JWXT_BASE}/student/for-std/program-completion-preview/info/{id}")),
        "jwxt.buildings" => ("GET", format!("{JWXT_BASE}/student/ws/room/get-buildings")),
        "jwxt.rooms" => ("GET", format!("{JWXT_BASE}/student/ws/room/get-rooms")),
        "jwxt.free_list" => ("POST", format!("{JWXT_BASE}/student/ws/room-borrow/free-list")),

        // ADWMH extras
        "adwmh.myapp" => ("GET", format!("{ADWMH_BASE}/commapp/myapp")),
        "adwmh.schoolbus" => ("GET", format!("{ADWMH_BASE}/schoolbus/all")),
        "adwmh.lostfound_campus" => ("GET", format!("{ADWMH_BASE}/lostfound/campus/all")),
        "adwmh.lostfound_type" => ("GET", format!("{ADWMH_BASE}/lostfound/type/all")),
        "adwmh.lostfound_all" => ("GET", format!("{ADWMH_BASE}/lostfound/all")),
        "adwmh.lostfound_save" => ("POST", format!("{ADWMH_BASE}/lostfound/saveupdate")),
        "adwmh.lostfound_delete" => ("POST", format!("{ADWMH_BASE}/lostfound/delete")),

        // One Portal / Dormitory
        "one.qinshi_info" => ("POST", format!("{CAS_BASE}/tp_up/up/subgroup/getQinshiInfo")),

        // Teaching Evaluation
        "evaluation.index" => ("GET", format!("{JWXT_BASE}/student/for-std/extra-system/student-summation-forstudent/index")),
        "evaluation.token_renew" => ("POST", format!("{EVALUATION_BASE}/token/renew")),
        "evaluation.search" => ("GET", format!("{EVALUATION_BASE}/api/v1/for-student/student-summation-forstudent/search")),
        "evaluation.submit" => ("POST", format!("{EVALUATION_BASE}/api/v1/for-student/student-summation-forstudent/submit")),

        // Attendance (Kqcard)
        "kqcard.class_water" => ("GET", format!("{KQCARD_BASE}/attendance-student/classWater/getClassWaterPage")),

        // Campus Notices
        "notice.jwc" => ("GET", NOTICE_JWC_URL.to_string()),
        "notice.graschool" => ("GET", NOTICE_GRASCHOOL_URL.to_string()),
        "notice.university" => ("GET", NOTICE_UNIVERSITY_URL.to_string()),

        _ => return Err(anyhow!("unknown sdk endpoint: {endpoint}")),
    };

    let mut req = match method {
        "POST" => client.http.post(&url),
        _ => client.http.get(&url),
    };

    let query = json_to_string_map(params.get("query"));
    if !query.is_empty() {
        req = req.query(&query);
    }

    if endpoint.starts_with("ycard.") {
        if let Some(tok) = params.get("token").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            req = req.header("Synjones-Auth", format!("bearer {tok}"));
        } else if let Some(tok) = client.ycard_token.read().await.as_deref() {
            req = req.header("Synjones-Auth", format!("bearer {tok}"));
        }
    }

    for (k, v) in json_to_string_map(params.get("headers")) {
        req = req.header(&k, &v);
    }

    if let Some(form_val) = params.get("form") {
        let form = json_to_string_map(Some(form_val));
        req = req.form(&form);
    } else if let Some(json_val) = params.get("json") {
        req = req.json(json_val);
    }

    let resp = req.send().await.with_context(|| format!("request failed: {endpoint}"))?;
    let status = resp.status().as_u16();
    let final_url = resp.url().to_string();
    let body = resp.text().await.unwrap_or_default();

    Ok(json!({
        "status": status,
        "url": final_url,
        "body": body,
    })
    .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_json_contains_core_groups() {
        let raw = endpoints_json();
        let parsed: Value = serde_json::from_str(&raw).expect("valid endpoints json");
        assert_eq!(parsed["openahu"]["serverIp"], OPENAHU_SERVER_IP);
        assert!(parsed["ycard"]["pay"].as_str().unwrap().contains("/blade-pay/pay"));
        assert!(parsed["jwxt"]["freeList"].as_str().unwrap().contains("free-list"));
    }
}
