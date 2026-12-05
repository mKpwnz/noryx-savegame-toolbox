//! Independent, evidence-preserving implementation of public-state diagnostic rules.
//! Missing data remains unknown; reference tool source is UNLICENSED and is not copied.
use super::Finding;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn number(data: &Value, path: &str) -> Option<f64> {
    data.pointer(path)?.as_f64().filter(|n| n.is_finite())
}
fn add(rows: &mut Vec<Finding>, level: &str, title: impl Into<String>, evidence: Value) {
    if rows.len() < 512 {
        rows.push(Finding {
            level: level.into(),
            title: title.into(),
            evidence,
        });
    }
}

pub fn live(data: &Value) -> Vec<Finding> {
    let mut rows = Vec::new();
    let mut incidents = BTreeMap::<String, Vec<Value>>::new();
    for item in data["active_incidents"]
        .as_array()
        .into_iter()
        .flatten()
        .take(4096)
    {
        let cause = ["root_message", "root_msg_key", "root_kind"]
            .iter()
            .find_map(|k| item[*k].as_str())
            .unwrap_or("Unknown incident cause");
        // Unresolved localization arguments distinguish causes when only the key is available.
        let signature = if item["root_message"].as_str().is_some() {
            cause.to_owned()
        } else {
            format!("{cause}:{}", item["root_msg_args"])
        };
        incidents.entry(signature).or_default().push(item.clone());
    }
    for (cause, evidence) in incidents {
        let level = if evidence
            .iter()
            .any(|e| e["confirmed"].as_bool() == Some(true))
        {
            "error"
        } else {
            "warn"
        };
        add(
            &mut rows,
            level,
            format!("{} incident(s): {cause}", evidence.len()),
            json!({"active_incidents":evidence}),
        );
    }
    for (field, title) in [
        ("stranded_vms", "Unplaced virtual machines"),
        ("degraded_control_planes", "Degraded control planes"),
    ] {
        if let Some(items) = data[field].as_array().filter(|items| !items.is_empty()) {
            add(
                &mut rows,
                "error",
                format!("{title}: {}", items.len()),
                json!({field:items}),
            );
        }
    }
    for field in ["pending_growth_requests", "pending_customer_requests"] {
        let pending: Vec<_> = data[field]
            .as_array()
            .into_iter()
            .flatten()
            .take(4096)
            .filter(|r| r["resolution"].is_null() || r["resolution"].as_str() == Some(""))
            .collect();
        if !pending.is_empty() {
            add(
                &mut rows,
                "warn",
                format!("{} unanswered {}", pending.len(), field.replace('_', " ")),
                json!({field:pending}),
            );
        }
    }
    for (used, total, title, threshold) in [
        (
            "/topbar/public_ips_used",
            "/topbar/public_ips_max",
            "Public IP allocation at capacity",
            1.,
        ),
        (
            "/topbar/heat_load_w",
            "/topbar/cooling_capacity_w",
            "Cooling near capacity",
            0.9,
        ),
        (
            "/topbar/uplink_egress_gbps",
            "/topbar/uplink_capacity_total_gbps",
            "Uplink near capacity",
            0.95,
        ),
    ] {
        if let (Some(a), Some(b)) = (number(data, used), number(data, total))
            && b > 0.
            && a >= b * threshold
        {
            add(
                &mut rows,
                if a > b { "error" } else { "warn" },
                title,
                json!({used:a,total:b}),
            );
        }
    }
    for (free, total, label) in [
        ("free_rack_u", "total_rack_u", "Rack space"),
        ("free_mem_mb", "total_mem_mb", "Memory"),
        ("free_ssd_gb", "total_ssd_gb", "Storage"),
        ("free_vcpu_milli", "total_vcpu_milli", "CPU"),
    ] {
        if let (Some(a), Some(b)) = (
            number(data, &format!("/capacity/{free}")),
            number(data, &format!("/capacity/{total}")),
        ) && b > 0.
            && a <= 0.
        {
            add(
                &mut rows,
                "warn",
                format!("{label} exhausted"),
                json!({free:a,total:b}),
            );
        }
    }
    for path in [
        "/topbar/facility_egress_drop_p",
        "/topbar/backbone_drop_p",
        "/topbar/appliance_fabric_drop_p",
        "/topbar/wan_drop_p_worst_az",
    ] {
        if let Some(value) = number(data, path).filter(|v| *v > 0.) {
            add(
                &mut rows,
                "error",
                format!("Packet loss: {:.2}%", value * 100.),
                json!({path:value}),
            );
        }
    }
    for (path, title) in [
        ("/customers_summary/at_risk", "Customers at risk"),
        ("/capacity/unplaceable_unit_count", "Units cannot be placed"),
        ("/loop_stats/host_failures", "Historical host failures"),
    ] {
        if let Some(value) = number(data, path).filter(|v| *v > 0.) {
            add(
                &mut rows,
                "warn",
                format!("{title}: {value:.0}"),
                json!({path:value}),
            );
        }
    }
    if number(data, "/topbar/cash_dollars").is_some_and(|v| v < 0.) {
        add(
            &mut rows,
            "error",
            "Negative cash",
            json!({"cash_dollars": data["topbar"]["cash_dollars"]}),
        );
    }
    if number(data, "/capacity/months_until_cash_out").is_some_and(|v| (0. ..1.).contains(&v)) {
        add(
            &mut rows,
            "warn",
            "Cash runway below one month",
            data["capacity"].clone(),
        );
    }
    if let (Some(left), Some(joined)) = (
        number(data, "/loop_stats/customers_churned"),
        number(data, "/loop_stats/prospects_accepted"),
    ) && joined > 0.
        && left / joined >= 0.1
    {
        add(
            &mut rows,
            "warn",
            format!("Historical customer churn: {:.0}%", left / joined * 100.),
            data["loop_stats"].clone(),
        );
    }
    if number(data, "/loop_stats/avg_satisfaction").is_some_and(|v| v < 0.9) {
        add(
            &mut rows,
            "warn",
            "Low average satisfaction",
            data["loop_stats"].clone(),
        );
    }
    if data["active_attack"]["active"].as_bool() == Some(true)
        || number(data, "/topbar/active_ddos_gbps").is_some_and(|v| v > 0.)
    {
        add(
            &mut rows,
            "error",
            "Active attack",
            data["active_attack"].clone(),
        );
    }
    additional_live(data, &mut rows);
    summarize_events(data, &mut rows);
    rows
}

fn summarize_events(data: &Value, rows: &mut Vec<Finding>) {
    let mut groups = BTreeMap::<String, Vec<&Value>>::new();
    for event in data["recent_events"]
        .as_array()
        .into_iter()
        .flatten()
        .take(4096)
    {
        if matches!(event["severity"].as_str(), Some("Warn" | "Error")) {
            groups
                .entry(event["kind"].as_str().unwrap_or("Unknown event").into())
                .or_default()
                .push(event);
        }
    }
    for (kind, evidence) in groups {
        add(
            rows,
            "warn",
            format!("{kind}: {} recent event(s)", evidence.len()),
            json!({"recent_events":evidence}),
        );
    }
    let failures: Vec<_> = data["log_tail"]
        .as_array()
        .into_iter()
        .flatten()
        .take(4096)
        .filter(|r| {
            let text = r["msg"].as_str().unwrap_or("").to_ascii_lowercase();
            ["error", "fail", "panic", "denied", "timeout", "invalid"]
                .iter()
                .any(|word| text.contains(word))
        })
        .collect();
    if !failures.is_empty() {
        add(
            rows,
            "info",
            format!("{} engine log entries mention failures", failures.len()),
            json!({"log_tail":failures}),
        );
    }
}

fn field<'a>(root: &'a rmpv::Value, key: &str) -> Option<&'a rmpv::Value> {
    crate::save::field(root, key).ok()
}
fn count(value: &rmpv::Value) -> Option<usize> {
    value
        .as_array()
        .map(Vec::len)
        .or_else(|| value.as_map().map(Vec::len))
}

pub fn offline(root: &rmpv::Value) -> (Value, Vec<Finding>) {
    let mut metrics = serde_json::Map::new();
    let mut rows = Vec::new();
    for key in [
        "scenario_id",
        "now",
        "game_status",
        "cash",
        "reputation",
        "debt",
        "bailouts_taken",
        "bailout_armed",
        "over_temp_minutes",
        "active_ddos_gbps",
    ] {
        let value = field(root, key)
            .and_then(|v| serde_json::to_value(v).ok())
            .unwrap_or(Value::Null);
        metrics.insert(key.into(), value);
    }
    for key in [
        "customers",
        "prospects",
        "racks",
        "hosts",
        "switches",
        "gateways",
        "edds",
        "cables",
        "patch_panels",
        "azs",
        "regions",
        "vm_allocations",
        "down_hosts",
        "maintenance_hosts",
        "recent_churns",
    ] {
        let amount = field(root, key).and_then(count);
        metrics.insert(format!("{key}_count"), json!(amount));
        if matches!(key, "down_hosts" | "maintenance_hosts" | "recent_churns")
            && amount.is_some_and(|n| n > 0)
        {
            add(
                &mut rows,
                "warn",
                format!("{}: {}", key.replace('_', " "), amount.unwrap_or(0)),
                json!({key:amount}),
            );
        }
    }
    if let Some(cash) = field(root, "cash").and_then(rmpv::Value::as_i64) {
        metrics.insert("cash_dollars".into(), json!(cash as f64 / 100_000_000.));
        if cash < 0 {
            add(
                &mut rows,
                "error",
                "Negative cash",
                json!({"microcents":cash}),
            );
        }
    }
    for key in ["bailouts_taken", "over_temp_minutes", "active_ddos_gbps"] {
        if let Some(n) = field(root, key)
            .and_then(rmpv::Value::as_u64)
            .filter(|n| *n > 0)
        {
            add(
                &mut rows,
                "warn",
                format!("{}: {n}", key.replace('_', " ")),
                json!({key:n}),
            );
        }
    }
    if field(root, "bailout_armed").and_then(rmpv::Value::as_bool) == Some(false) {
        add(
            &mut rows,
            "warn",
            "Bailout safety net spent",
            json!({"bailout_armed":false}),
        );
    }
    if field(root, "debt").is_some_and(|v| !v.is_nil()) {
        add(
            &mut rows,
            "info",
            "Outstanding debt",
            metrics["debt"].clone(),
        );
    }
    if field(root, "active_attack").is_some_and(|v| !v.is_nil()) {
        add(
            &mut rows,
            "warn",
            "Attack recorded in selected save",
            json!({"field":"active_attack"}),
        );
    }
    if field(root, "game_status")
        .and_then(rmpv::Value::as_map)
        .is_some_and(|m| m.iter().any(|(k, _)| k.as_str() == Some("Lost")))
    {
        add(
            &mut rows,
            "error",
            "Run ended in a loss",
            metrics["game_status"].clone(),
        );
    }
    let logs: Vec<_> = field(root, "log")
        .and_then(rmpv::Value::as_array)
        .into_iter()
        .flatten()
        .rev()
        .take(128)
        .filter_map(|r| serde_json::to_value(r).ok())
        .collect();
    metrics.insert("recent_saved_log_newest_first".into(), json!(logs));
    (Value::Object(metrics), rows)
}

fn additional_live(data: &Value, rows: &mut Vec<Finding>) {
    if number(data, "/capacity/free_power_w").is_some_and(|v| v < 0.) {
        add(
            rows,
            "error",
            "Power budget exceeded",
            data["capacity"].clone(),
        );
    }
    let blocked: Vec<_> = data["service_gates"]
        .as_array()
        .into_iter()
        .flatten()
        .take(4096)
        .filter(|v| v["open"].as_bool() == Some(false))
        .collect();
    if !blocked.is_empty() {
        add(
            rows,
            "info",
            format!(
                "{} service gates closed (may be intentional)",
                blocked.len()
            ),
            json!({"service_gates":blocked}),
        );
    }
    let migrations = data["recent_events"]
        .as_array()
        .into_iter()
        .flatten()
        .take(4096)
        .filter(|v| v["kind"].as_str() == Some("VmMigrated"))
        .count();
    if migrations >= 50 {
        add(
            rows,
            "info",
            format!("{migrations} recent VM migrations; inspect for sustained placement churn"),
            json!({"count":migrations,"field":"recent_events"}),
        );
    }
    if number(data, "/loop_stats/rep_milestones_down").is_some_and(|v| v > 0.) {
        add(
            rows,
            "info",
            "Reputation declined earlier in this run",
            data["loop_stats"].clone(),
        );
    }
    if let (Some(cash), Some(rate)) = (
        number(data, "/topbar/cash_dollars"),
        number(data, "/capacity/cash_minute"),
    ) && cash > 0.
        && rate < 0.
        && cash / -rate < 60.
    {
        add(
            rows,
            "warn",
            "Cash runway below one hour",
            json!({"cash_dollars":cash,"cash_minute":rate}),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_and_zero_capacity_are_not_healthy_or_exhausted() {
        assert!(live(&json!({})).is_empty());
        assert!(live(&json!({"capacity":{"total_mem_mb":0,"free_mem_mb":0}})).is_empty());
        let (metrics, findings) = offline(&rmpv::Value::Map(Vec::new()));
        assert!(metrics["cash"].is_null());
        assert!(findings.is_empty());
    }
    #[test]
    fn completed_requests_are_not_outstanding_and_causes_remain_distinct() {
        let findings = live(
            &json!({"pending_growth_requests":[{"resolution":"Approved"},{"resolution":null}], "active_incidents":[{"root_message":"A", "confirmed":true},{"root_message":"A","confirmed":false},{"root_message":"B"}]}),
        );
        assert_eq!(findings.len(), 3);
        assert!(findings.iter().any(|f| f.title.starts_with("2 incident")));
        assert!(findings.iter().any(|f| f.title.starts_with("1 unanswered")));
    }
}
