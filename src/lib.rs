use wasm_bindgen::prelude::*;
use web_sys::{window, HtmlCanvasElement, CanvasRenderingContext2d};
use js_sys::Math;

#[wasm_bindgen]
pub struct KebunAngkaGame {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    num1: u32,
    num2: u32,
    answer: u32,
}

#[wasm_bindgen]
impl KebunAngkaGame {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<KebunAngkaGame, JsValue> {
        let document = window().unwrap().document().unwrap();
        let canvas = document.get_element_by_id(canvas_id)
            .ok_or_else(|| JsValue::from_str("Canvas not found"))?
            .dyn_into::<HtmlCanvasElement>()?;
        let ctx = canvas.get_context("2d")?
            .ok_or_else(|| JsValue::from_str("2D context failed"))?
            .dyn_into::<CanvasRenderingContext2d>()?;
        
        Ok(KebunAngkaGame {
            canvas,
            ctx,
            num1: 0,
            num2: 0,
            answer: 0,
        })
    }

    pub fn new_round(&mut self) {
        self.num1 = (Math::random() * 5.0) as u32 + 1;
        self.num2 = (Math::random() * 5.0) as u32 + 1;
        self.answer = self.num1 + self.num2;
        self.draw();
    }

    pub fn draw(&self) {
        self.ctx.clear_rect(0.0, 0.0, self.canvas.width() as f64, self.canvas.height() as f64);
        self.ctx.set_fill_style(&"#2f6e45".into());
        self.ctx.fill_text(&format!("{} + {} = ?", self.num1, self.num2), 50.0, 100.0).ok();
    }

    pub fn check_answer(&self, ans: u32) -> bool {
        ans == self.answer
    }
}