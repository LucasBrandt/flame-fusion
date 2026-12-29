//! Renders an invoice from a template, with filters and functions of our own.
use minijinja::{context, Environment, Error, ErrorKind};
use serde::Serialize;

#[derive(Serialize)]
struct Line {
    name: &'static str,
    qty: u32,
    price: f64,
}

const INVOICE: &str = "\
{% macro money(x) %}{{ x|cents }}{% endmacro -%}
Invoice for {{ customer|upper }}
{% for l in lines %}
{{- loop.index }}. {{ l.name }}{% if l.qty > 1 %} x{{ l.qty }}{% endif %}: {{ money(l.qty * l.price) }}
{% else %}nothing bought
{% endfor -%}
{% set total = lines|map(attribute='price')|list|sum -%}
Prices add up to {{ money(total) }}{{ note|default(' (no note)') }}
";

fn cents(value: f64, currency: Option<String>) -> String {
    format!("{value:.2} {}", currency.unwrap_or_else(|| "EUR".into()))
}
fn repeat(s: String, n: usize) -> Result<String, Error> {
    if n > 5 {
        return Err(Error::new(ErrorKind::InvalidOperation, "too often"));
    }
    Ok(s.repeat(n))
}

fn main() -> Result<(), Error> {
    let mut env = Environment::new();
    env.add_filter("cents", cents);
    env.add_function("repeat", repeat);
    env.add_template("invoice", INVOICE)?;
    let t = env.get_template("invoice")?;
    let lines = vec![Line { name: "pen", qty: 3, price: 1.2 }, Line { name: "desk", qty: 1, price: 240.0 }];
    print!("{}", t.render(context! { customer => "Ann & Co", lines })?);
    print!("{}", t.render(context! { customer => "bob", lines => Vec::<Line>::new(), note => "!" })?);
    println!("{}", env.render_str("{{ [3, 1, 2]|sort|join('-') }} {{ 'a' in 'cat' }} {{ 7 // 2 }} {{ {'k': [1, 2.5]}['k'][1] }}", ())?);
    println!("{}", env.render_str("{{ repeat('ab', 2) ~ 1 }} {{ x is defined }}", ())?);
    for bad in ["{{ 1 + }}", "{{ repeat('a', 9) }}", "{{ nope() }}", "{% if x %}"] {
        let e = env.render_str(bad, ()).unwrap_err();
        println!("{:?}: {e}", e.kind());
    }
    Ok(())
}
