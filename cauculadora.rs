//!Calculadora simples para as quatro operações básicas.
//!
//! Estudo da linguagem Rust, abrangendo sua sintaxe,
//! recursos nativos e funções básicas da biblioteca padrão.

use std::io;

fn main(){
    println!("===== Calculadora ========");
    println!("Digite o primeiro número:");
    let mut entrada1 = String::new();
    io::stdin()
        .read_line(&mut entrada1)
        .expect("Falha ao ler o número");
    let num1: f64 = entrada1.trim().parse().expect("Digite um número!");

    println!("Digite o sinal da operação: ( + , - , * , / ):");
    let mut operacao = String::new();
    io::stdin()
        .read_line(&mut operacao)
        .expect("Falha ao ler a operação");
    let operacao = operacao.trim();
    
    println!("Digite o segundo número:");
    let mut entrada2 = String::new();
    io::stdin()
        .read_line(&mut entrada2)
        .expect("Falha ao ler o número");
    let num2: f64 = entrada2.trim().parse().expect("Digite um número!");

    if operacao == "+" {
        let resultado = num1+num2;
        println!("O resultado: {}", resultado);
    } else if operacao == "-"{
        let resultado = num1-num2;
        println!("O resultado: {}", resultado);
    } else if operacao == "*"{
        let resultado = num1*num2;
        println!("O resultado: {}", resultado);
    } else if operacao == "/"{
        if num2 == 0.0 {
            eprintln!("Erro: divisão por zero é indefinida.");
        } else {
            let resultado = num1/num2;
            println!("O resultado: {}", resultado);
        }
    }else {
        eprintln!("Erro: Operação inválida, tente novamente seguindo: \n Soma: + \n Subtração: - \n Multiplicação: * \n Divisão: /")
    }
    
}