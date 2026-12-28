use std::io;

fn main(){
    println!("===== Cauculadora ========");
    println!("Digite o primeiro numero:");
    let mut entrada1 = String::new();
    io::stdin()
        .read_line(&mut entrada1)
        .expect("Falha ao ler o numero");
    let num1: f64 = entrada1.trim().parse().expect("Digite um numero!");
    println!("Digite o sinal da operacao: ( + , - , * , / ):");
    let mut operacao = String::new();
    io::stdin()
        .read_line(&mut operacao)
        .expect("Falha ao ler a operacao");
    let operacao = operacao.trim();
    println!("Digite o segundo numero:");
    let mut entrada2 = String::new();
    io::stdin()
        .read_line(&mut entrada2)
        .expect("Falha ao ler o numero");
    let num2: f64 = entrada2.trim().parse().expect("Digite um numero!");

    if operacao == "+" {
        let resultado = num1+num2;
        println!("O resultado da sua operacao eh: {}", resultado);
    } else if operacao == "-"{
        let resultado = num1-num2;
        println!("O resultado da sua operacao eh: {}", resultado);
    } else if operacao == "*"{
        let resultado = num1*num2;
        println!("O resultado da sua operacao eh: {}", resultado);
    } else if operacao == "/"{
        let resultado = num1/num2;
        println!("O resultado da sua operacao eh: {}", resultado);
    }else {
    }
    
}