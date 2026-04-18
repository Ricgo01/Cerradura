use std::collections::HashSet;
use crate::modelos::{Item, Produccion};

// Esta funcion calcula la cerradura LR(0) dado un conjunto de items iniciales y la gramatica
pub fn calcular_cerradura(items_iniciales: Vec<Item>, gramatica: &[Produccion]) -> Vec<Item> {
    // Construimos el conjunto de no-terminales desde la gramatica real
    // Cualquier simbolo que aparece como cabeza de una produccion es un no-terminal
    let no_terminales: HashSet<String> = gramatica.iter().map(|p| p.izquierda.clone()).collect();

    let mut cerradura = items_iniciales.clone();

    // Usamos un HashSet para llevar registro de los items ya vistos y evitar repetidos
    let mut vistos: HashSet<Item> = HashSet::new();
    for item in &items_iniciales {
        vistos.insert(item.clone());
    }

    // Recorremos el vector de cerradura con indice, agregando items nuevos al final
    let mut i = 0;
    while i < cerradura.len() {
        let item_actual = cerradura[i].clone();

        // Obtenemos el simbolo que esta justo despues del punto en el item actual
        if let Some(simbolo_esperado) = item_actual.derecha.chars().nth(item_actual.punto) {
            // Convertimos el char a String para comparar contra el conjunto de no-terminales
            let simbolo_str = simbolo_esperado.to_string();

            // Si ese simbolo es un no-terminal de la gramatica, expandimos sus producciones
            if no_terminales.contains(&simbolo_str) {

                // Buscamos todas las producciones cuya cabeza sea ese no-terminal
                for prod in gramatica.iter().filter(|p| p.izquierda == simbolo_str) {
                    // Creamos un nuevo item con el punto al inicio de esa produccion
                    let nuevo_item = Item {
                        izquierda: prod.izquierda.clone(),
                        derecha: prod.derecha.clone(),
                        punto: 0,
                    };

                    // Si el item no habia sido agregado antes, lo incluimos en la cerradura
                    if vistos.insert(nuevo_item.clone()) {
                        println!("  Agregando: el punto esta antes de '{}', agrego: {}",
                                 simbolo_str, nuevo_item);
                        cerradura.push(nuevo_item);
                    }
                }
            }
        }
        i += 1;
    }

    cerradura
}