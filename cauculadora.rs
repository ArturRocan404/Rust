//!Calculadora simples para as quatro operações básicas.
//!
//! Estudo da linguagem Rust, abrangendo sua sintaxe,
//! recursos nativos e funções básicas da biblioteca padrão.

use std::io;

fn main(){
    loop {    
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
        
        if operacao == "!"{
            if num1 < 0.0{
                eprintln!("Erro: Fatorial de negativos.");
                continue
            } else if num1 > 34.0 {
                eprintln!("Erro: Fatorial muito grande.");
                continue
            }
            println!("Digite zero no proximo campo.");

        }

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
        } else if operacao == "**"{
            let resultado = num1.powf(num2);
            println!("O resultado: {}", resultado);
        } else if operacao == "rr"{
            let resultado = num1.powf(1.0/num2);
            println!("O resultado: {}", resultado);
        } else if operacao == "%"{
            let resultado = num1%num2;
            println!("O resultado: {}", resultado);
        } else if operacao == "!" {
            
            let mut aux = 1;
            for i in 1..= (num1.trunc() as u128) {
                aux = aux*i;
            }
            let resultado = aux;
            println!("O resultado: {}", resultado);
        } else {
            eprintln!("Erro: Operação inválida, tente novamente seguindo:
            \n Soma: +
            \n Subtração: -
            \n Multiplicação: *
            \n Divisão: /
            \n Potenciação: **
            \n Raiz: r
            \n Resto: %
            \n Fatorial: !");
        }
        println!("\n Deseja fazer uma nova conta?");
        let mut resposta = String::new();
        io::stdin()
            .read_line(&mut resposta)
            .expect("Erro: Falha ao ler a resposta!");
        if resposta.trim() == "S" || resposta.trim() == "s" {
            continue
        } else {
            println!("Encerrando cauculos!");
            break
        }
    }    
}