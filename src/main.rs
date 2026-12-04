use eframe::egui;
use arboard::Clipboard;
use serde::{Deserialize, Serialize};
use std::fs;
use directories::ProjectDirs;

// ==========================================
// ESTRUCTURA DE DATOS
// ==========================================
#[derive(Serialize, Deserialize, Clone)]
struct Respuesta {
    texto: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct Categoria {
    nombre: String,
    respuestas: Vec<Respuesta>,
}

#[derive(Serialize, Deserialize, Clone)]
struct DatosApp {
    categorias: Vec<Categoria>,
    categoria_activa: Option<usize>,
    respuesta_activa: Option<usize>,
}

impl Default for DatosApp {
    fn default() -> Self {
        Self {
            categorias: vec![
                Categoria {
                    nombre: "SALUDOS".into(),
                    respuestas: vec![
                        Respuesta { texto: "¡Hola! Gracias por contactarnos, en breve le estaremos atendiendo.".into() },
                    ],
                },
                Categoria {
                    nombre: "DESPEDIDAS".into(),
                    respuestas: vec![
                        Respuesta { texto: "¡Buen día! En breve le estaremos atendiendo.".into() },
                    ],
                },
                Categoria {
                    nombre: "CONSULTAS".into(),
                    respuestas: vec![],
                },
            ],
            categoria_activa: Some(0),
            respuesta_activa: None,
        }
    }
}

// ==========================================
// ESTADO DE LA INTERFAZ
// ==========================================
#[derive(PartialEq)]
enum VentanaModal {
    Ninguna,
    Configuracion,
    NuevaCategoria,
    NuevaRespuesta,
    BorrarCategoria,
}

struct App {
    datos: DatosApp,
    modal: VentanaModal,
    input_nombre_cat: String,
    input_texto_resp: String,
    input_id_cat_resp: usize,
    input_cat_borrar: Vec<bool>,
    modo_oscuro: bool,
    clipboard: Option<Clipboard>,
    toast: Option<(String, f64)>,
    archivo_datos: std::path::PathBuf,
}

impl App {
    fn new() -> Self {
        let proj_dirs = ProjectDirs::from("com", "camilo", "RespuestasRapidas").unwrap();
        let archivo_datos = proj_dirs.data_dir().join("datos.json");
        
        if let Some(parent) = archivo_datos.parent() {
            fs::create_dir_all(parent).unwrap_or_default();
        }

        let datos = fs::read_to_string(&archivo_datos)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        Self {
            datos,
            modal: VentanaModal::Ninguna,
            input_nombre_cat: String::new(),
            input_texto_resp: String::new(),
            input_id_cat_resp: 0,
            input_cat_borrar: Vec::new(),
            modo_oscuro: true,
            clipboard: Clipboard::new().ok(),
            toast: None,
            archivo_datos,
        }
    }

    fn guardar_datos(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.datos) {
            let _ = fs::write(&self.archivo_datos, json);
        }
    }

    fn copiar(&mut self, texto: String) {
        if let Some(cb) = &mut self.clipboard {
            if cb.set_text(texto).is_ok() {
                self.toast = Some(("✅ Copiado".into(), 2.0));
            }
        }
    }
}

// ==========================================
// INTERFAZ GRÁFICA
// ==========================================
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.modo_oscuro { egui::Visuals::dark() } else { egui::Visuals::light() });

        if let Some((_, tiempo)) = &mut self.toast {
            *tiempo -= ctx.input(|i| i.stable_dt) as f64;
            if *tiempo <= 0.0 { self.toast = None; }
        }

        // --- BARRA SUPERIOR ---
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.vertical_centered(|ui| {
                ui.heading(egui::RichText::new("RESPUESTAS RAPIDAS").strong());
            });
            ui.add_space(4.0);
        });

        // --- BARRA INFERIOR (Iconos en vez de números) ---
        egui::TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let num_btn = 8;
                let ancho_disponible = ui.available_width();
                let ancho_btn = (ancho_disponible / num_btn as f32) - 4.0;

                // Usamos una fuente más grande para que los iconos se vean bien
                let btn = |ui: &mut egui::Ui, icono: &str, ancho: f32| -> egui::Response {
                    ui.add_sized([ancho, 30.0], egui::Button::new(egui::RichText::new(icono).size(16.0)))
                };

                // 1. Configuración
                if btn(ui, "⚙", ancho_btn).on_hover_text("Configuración").clicked() {
                    self.modal = VentanaModal::Configuracion;
                }
                // 2. Nueva Categoría
                if btn(ui, "📁+", ancho_btn).on_hover_text("Nueva Categoría").clicked() {
                    self.input_nombre_cat.clear();
                    self.modal = VentanaModal::NuevaCategoria;
                }
                // 3. Nueva Respuesta
                if btn(ui, "📝+", ancho_btn).on_hover_text("Nueva Respuesta").clicked() {
                    self.input_texto_resp.clear();
                    if !self.datos.categorias.is_empty() {
                        self.modal = VentanaModal::NuevaRespuesta;
                    } else {
                        self.toast = Some(("⚠️ Primero crea una categoría".into(), 2.0));
                    }
                }
                // 4. Eliminar Categoría
                if btn(ui, "📁-", ancho_btn).on_hover_text("Eliminar Categoría").clicked() {
                    self.input_cat_borrar = vec![false; self.datos.categorias.len()];
                    self.modal = VentanaModal::BorrarCategoria;
                }
                // 5. Eliminar Respuesta
                if btn(ui, "🗑", ancho_btn).on_hover_text("Eliminar Respuesta").clicked() {
                    if let (Some(ci), Some(ri)) = (self.datos.categoria_activa, self.datos.respuesta_activa) {
                        if let Some(cat) = self.datos.categorias.get_mut(ci) {
                            if ri < cat.respuestas.len() {
                                cat.respuestas.remove(ri);
                                self.datos.respuesta_activa = None;
                                self.guardar_datos();
                                self.toast = Some(("Respuesta eliminada".into(), 2.0));
                            }
                        }
                    }
                }
                // 6. Minimizar
                if btn(ui, "🗕", ancho_btn).on_hover_text("Minimizar").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                // 7. Maximizar
                if btn(ui, "🗖", ancho_btn).on_hover_text("Maximizar").clicked() {
                    let maximizado = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximizado));
                }
                // 8. Cerrar
                if btn(ui, "🗙", ancho_btn).on_hover_text("Cerrar").clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.add_space(4.0);
        });

        // --- PANEL IZQUIERDO (Categorías) ---
        egui::SidePanel::left("categorias_panel")
            .resizable(true)
            .default_width(200.0)
            .show(ctx, |ui| {
                ui.add_space(10.0);
                ui.heading("CATEGORIAS");
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, cat) in self.datos.categorias.iter().enumerate() {
                        let seleccionada = self.datos.categoria_activa == Some(i);
                        let color_texto = if seleccionada { egui::Color32::LIGHT_GREEN } else { ui.visuals().text_color() };
                        
                        if ui.add(egui::SelectableLabel::new(seleccionada, egui::RichText::new(&cat.nombre).color(color_texto))).clicked() {
                            self.datos.categoria_activa = Some(i);
                            self.datos.respuesta_activa = None;
                        }
                    }
                });
            });

        // --- PANEL CENTRAL (Respuestas) ---
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let mut texto_a_copiar = None;

                if let Some(ci) = self.datos.categoria_activa {
                    if let Some(cat) = self.datos.categorias.get(ci) {
                        for (ri, resp) in cat.respuestas.iter().enumerate() {
                            let seleccionada = self.datos.respuesta_activa == Some(ri);
                            
                            let marco = egui::Frame::group(ui.style())
                                .fill(if self.modo_oscuro { egui::Color32::from_rgb(50, 50, 50) } else { egui::Color32::from_rgb(240, 240, 240) })
                                .stroke(egui::Stroke::new(1.0_f32, if seleccionada { egui::Color32::LIGHT_BLUE } else { egui::Color32::DARK_GRAY }));

                            let mut copiar_texto = None;

                            marco.show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                let texto = egui::RichText::new(&resp.texto).size(16.0);
                                if ui.add(egui::Label::new(texto).sense(egui::Sense::click())).clicked() {
                                    self.datos.respuesta_activa = Some(ri);
                                    copiar_texto = Some(resp.texto.clone());
                                }
                            });

                            if let Some(texto) = copiar_texto {
                                texto_a_copiar = Some(texto);
                            }

                            ui.add_space(10.0);
                        }
                    }
                } else {
                    ui.centered_and_justified(|ui| { ui.label("Selecciona una categoría"); });
                }

                if let Some(texto) = texto_a_copiar {
                    self.copiar(texto);
                }
            });
        });

        // --- VENTANAS EMERGENTES ---
        if self.modal == VentanaModal::Configuracion {
            egui::Window::new("Configuración")
                .collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.checkbox(&mut self.modo_oscuro, "Modo Oscuro");
                    ui.separator();
                    ui.label("Información del Software:");
                    ui.label("Respuestas Rápidas v0.1.0");
                    ui.separator();
                    ui.label("Desarrollador: Camilo González Delgado");
                    ui.label("Correo: camilo.kdt09@gmail.com");
                    ui.add_space(10.0);
                    if ui.button("Cerrar").clicked() { self.modal = VentanaModal::Ninguna; }
                });
        }

        if self.modal == VentanaModal::NuevaCategoria {
            egui::Window::new("Nueva Categoría")
                .collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Nombre de la categoría:");
                    ui.text_edit_singleline(&mut self.input_nombre_cat);
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Guardar").clicked() && !self.input_nombre_cat.is_empty() {
                            self.datos.categorias.push(Categoria { nombre: self.input_nombre_cat.clone(), respuestas: vec![] });
                            self.guardar_datos();
                            self.modal = VentanaModal::Ninguna;
                        }
                        if ui.button("Cancelar").clicked() { self.modal = VentanaModal::Ninguna; }
                    });
                });
        }

        if self.modal == VentanaModal::NuevaRespuesta {
            egui::Window::new("Nueva Respuesta Rápida")
                .collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Selecciona la categoría:");
                    egui::ComboBox::from_id_salt("combo_cat")
                        .selected_text(self.datos.categorias.get(self.input_id_cat_resp).map(|c| &c.nombre).unwrap_or(&"".to_string()))
                        .show_ui(ui, |ui| {
                            for (i, cat) in self.datos.categorias.iter().enumerate() {
                                ui.selectable_value(&mut self.input_id_cat_resp, i, &cat.nombre);
                            }
                        });
                    ui.add_space(5.0);
                    ui.label("Texto de la respuesta:");
                    ui.text_edit_multiline(&mut self.input_texto_resp);
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Guardar").clicked() && !self.input_texto_resp.is_empty() {
                            if let Some(cat) = self.datos.categorias.get_mut(self.input_id_cat_resp) {
                                cat.respuestas.push(Respuesta { texto: self.input_texto_resp.clone() });
                                self.guardar_datos();
                                self.modal = VentanaModal::Ninguna;
                            }
                        }
                        if ui.button("Cancelar").clicked() { self.modal = VentanaModal::Ninguna; }
                    });
                });
        }

        if self.modal == VentanaModal::BorrarCategoria {
            egui::Window::new("Eliminar Categorías")
                .collapsible(false).resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Selecciona las categorías a eliminar:");
                    for (i, cat) in self.datos.categorias.iter().enumerate() {
                        if i < self.input_cat_borrar.len() {
                            ui.checkbox(&mut self.input_cat_borrar[i], &cat.nombre);
                        }
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Eliminar Seleccionadas").clicked() {
                            for i in (0..self.datos.categorias.len()).rev() {
                                if i < self.input_cat_borrar.len() && self.input_cat_borrar[i] {
                                    self.datos.categorias.remove(i);
                                }
                            }
                            self.datos.categoria_activa = if self.datos.categorias.is_empty() { None } else { Some(0) };
                            self.datos.respuesta_activa = None;
                            self.guardar_datos();
                            self.modal = VentanaModal::Ninguna;
                        }
                        if ui.button("Cancelar").clicked() { self.modal = VentanaModal::Ninguna; }
                    });
                });
        }

        if let Some((msg, _)) = &self.toast {
            egui::Window::new("toast")
                .title_bar(false).resizable(false).interactable(false)
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -60.0])
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new(msg).color(egui::Color32::LIGHT_GREEN).strong());
                });
            ctx.request_repaint();
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 700.0])
            .with_min_inner_size([600.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Respuestas Rápidas",
        options,
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
}
