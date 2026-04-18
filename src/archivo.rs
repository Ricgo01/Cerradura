use std::fs;
use crate::modelos::Produccion;

// Esta funcion lee el archivo de texto y convierte cada linea en una produccion de la gramatica
pub fn leer_gramatica(ruta: &str) -> Vec<Produccion> {
    // Intentamos leer el contenido completo del archivo, y terminamos con error si no existe
    let contenido = fs::read_to_string(ruta)
        .unwrap_or_else(|_| panic!("ERROR: No se pudo leer el archivo en: {}", ruta));

    let mut producciones = Vec::new();

    for linea in contenido.lines() {
        let linea = linea.trim();

        // Ignoramos las lineas vacias que pueda tener el archivo
        if linea.is_empty() {
            continue;
        }

        // Separamos la cabeza del cuerpo usando la flecha "->"
        let partes: Vec<&str> = linea.split("->").collect();

        // Solo procesamos la linea si tiene exactamente una cabeza y un cuerpo
        if partes.len() == 2 {
            producciones.push(Produccion {
                izquierda: partes[0].trim().to_string(),
                derecha: partes[1].trim().to_string(),
            });
        }
    }

    producciones
}