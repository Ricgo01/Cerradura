// Declaramos los tres modulos que creamos para que Rust los compile
mod modelos;
mod archivo;
mod cerradura;

// Traemos lo que necesitamos de cada modulo
use modelos::Item;
use archivo::leer_gramatica;
use cerradura::calcular_cerradura;

fn main() {
    println!("CALCULADORA DE CERRADURA LR(0)\n");

    // Leemos el primer argumento de la linea de comandos como la ruta del archivo
    // Si no se pasa ninguno, usamos gramatica1.txt por defecto
    let args: Vec<String> = std::env::args().collect();
    let ruta_txt = if args.len() > 1 {
        &args[1]
    } else {
        println!("Uso: cargo run -- <ruta_gramatica>");
        println!("Ejemplo: cargo run -- gramaticas/gramaticapablo.txt");
        println!("Usando gramatica por defecto...\n");
        "gramaticas/gramatica1.txt"
    };
    println!("Cargando gramatica desde: {}", ruta_txt);
    let gramatica = leer_gramatica(ruta_txt);

    // Mostramos todas las producciones que fueron cargadas
    println!("Gramatica cargada:");
    for prod in &gramatica {
        // Si el lado derecho esta vacio, mostramos 'e' para representar Epsilon
        let der = if prod.derecha.is_empty() { "e" } else { &prod.derecha };
        println!("  {} -> {}", prod.izquierda, der);
    }
    println!("----------------------------------");

    // Leemos el simbolo inicial desde la primera produccion cargada del archivo
    let simbolo_inicial = gramatica.first()
        .expect("ERROR: La gramatica esta vacia, revisa el archivo.")
        .izquierda
        .clone();

    // Creamos el item inicial aumentado (S' -> .E), donde E es el simbolo inicial real
    // S' (S prima) es la produccion aumentada que se agrega en LR(0)
    let item_entrada = Item {
        izquierda: "S'".to_string(),
        derecha: simbolo_inicial,
        punto: 0,
    };
    let items_iniciales = vec![item_entrada.clone()];

    println!("\nITEM DE ENTRADA INICIAL:");
    println!("  {}", item_entrada);

    // Ejecutamos el algoritmo de cerradura delegando a cerradura.rs
    println!("\nPROCESO DE CERRADURA:");
    let cerradura_final = calcular_cerradura(items_iniciales, &gramatica);

    // Mostramos el conjunto final de items que conforman la cerradura
    println!("\nCONJUNTO FINAL DE ITEMS (CERRADURA COMPLETA):");
    for (i, item) in cerradura_final.iter().enumerate() {
        println!("  {}) {}", i + 1, item);
    }
    println!("\n----------------------------------");
}