use std::vec;

pub enum OperationType {
    Function,
    Operator,
}
pub struct Operation {
    argc: usize,
    func: fn(&[f64]) -> f64,
    operation_type: OperationType,
    priority: i8,
}

impl Operation {
    fn new(
        argc: usize,
        func: fn(&[f64]) -> f64,
        operation_type: OperationType,
        priority: i8,
    ) -> Self {
        Operation {
            argc,
            func,
            operation_type,
            priority,
        }
    }
}

pub struct Calculator {
    operations: std::collections::HashMap<String, Operation>,
}

impl Calculator {
    pub fn new() -> Self {
        let mut operations = std::collections::HashMap::new();
        operations.insert(
            "+".to_string(),
            Operation::new(2, |args| args[0] + args[1], OperationType::Operator, 1),
        );
        operations.insert(
            "-".to_string(),
            Operation::new(2, |args| args[0] - args[1], OperationType::Operator, 1),
        );
        operations.insert(
            "*".to_string(),
            Operation::new(2, |args| args[0] * args[1], OperationType::Operator, 2),
        );
        operations.insert(
            "/".to_string(),
            Operation::new(2, |args| args[0] / args[1], OperationType::Operator, 2),
        );
        operations.insert(
            "^".to_string(),
            Operation::new(2, |args| args[0].powf(args[1]), OperationType::Operator, 3),
        );
        operations.insert(
            "sin".to_string(),
            Operation::new(1, |args| args[0].sin(), OperationType::Function, 4),
        );
        operations.insert(
            "cos".to_string(),
            Operation::new(1, |args| args[0].cos(), OperationType::Function, 4),
        );
        operations.insert(
            "tan".to_string(),
            Operation::new(1, |args| args[0].tan(), OperationType::Function, 4),
        );
        operations.insert(
            "lg".to_string(),
            Operation::new(1, |args| args[0].log10(), OperationType::Function, 4),
        );
        operations.insert(
            "ln".to_string(),
            Operation::new(1, |args| args[0].ln(), OperationType::Function, 4),
        );
        operations.insert(
            "sqrt".to_string(),
            Operation::new(1, |args| args[0].sqrt(), OperationType::Function, 4),
        );
        operations.insert(
            "abs".to_string(),
            Operation::new(1, |args| args[0].abs(), OperationType::Function, 4),
        );
        Calculator { operations }
    }
    fn calculate_head(
        &self,
        nums: &mut Vec<f64>,
        ops: &mut Vec<String>,
        argcs: &mut Vec<usize>,
    ) -> Result<(), String> {
        if let Some(op) = ops.pop() {
            if let Some(operation) = self.operations.get(&op) {
                if nums.len() < operation.argc {
                    return Err("Insufficient operands".to_string());
                }
                match operation.operation_type {
                    OperationType::Function => {
                        if operation.argc != argcs.last().cloned().unwrap_or(0)
                            && operation.argc != 0
                        {
                            return Err("Argument count mismatch".to_string());
                        }
                        let args: Vec<f64> = nums
                            .drain(nums.len() - argcs.pop().unwrap_or(operation.argc)..)
                            .collect();
                        let result = (operation.func)(&args);
                        nums.push(result);
                        Ok(())
                    }
                    OperationType::Operator => {
                        let args: Vec<f64> = nums.drain(nums.len() - operation.argc..).collect();
                        let result = (operation.func)(&args);
                        nums.push(result);
                        Ok(())
                    }
                }
            } else {
                Err("Unknown operation".to_string())
            }
        } else {
            Err("No operation to perform".to_string())
        }
    }
    fn get_priority(&self, op: &str) -> i8 {
        if let Some(operation) = self.operations.get(op) {
            operation.priority
        } else {
            -1
        }
    }
    pub fn calculate(&self, expression: &str) -> Result<f64, String> {
        let mut nums: Vec<f64> = Vec::new();
        let mut ops: Vec<String> = Vec::new();
        let mut argcs: Vec<usize> = Vec::new();
        let mut tokens: Vec<String> = vec!["(".to_string()];
        let mut i: usize = 0;
        while i < expression.len() {
            let ch: &str = &expression[i..i + 1];
            if ch == " " {
                i += 1;
            } else if ch >= "0" && ch <= "9" {
                let mut num_str = String::new();
                while i < expression.len()
                    && (&expression[i..i + 1] >= "0" && &expression[i..i + 1] <= "9"
                        || &expression[i..i + 1] == ".")
                {
                    num_str.push_str(&expression[i..i + 1]);
                    i += 1;
                }
                tokens.push(num_str);
            } else if ch == "-" && "(,".contains(tokens.last().unwrap()) {
                tokens.push("-1".to_string());
                tokens.push("*".to_string());
                i += 1;
            } else if "+-*/^()".contains(ch) {
                tokens.push(ch.to_string());
                i += 1;
            } else if ch >= "a" && ch <= "z" {
                let mut func_str = String::new();
                while i < expression.len()
                    && &expression[i..i + 1] >= "a"
                    && &expression[i..i + 1] <= "z"
                {
                    func_str.push_str(&expression[i..i + 1]);
                    i += 1;
                }
                tokens.push(func_str);
            } else {
                return Err("Invalid character in expression".to_string());
            }
        }
        tokens.push(")".to_string());
        for token in tokens {
            if token == "," {
                while ops.last().unwrap() != "(" {
                    self.calculate_head(&mut nums, &mut ops, &mut argcs)?;
                    let last_argc = argcs.pop().unwrap_or(0);
                    argcs.push(last_argc + 1);
                }
            } else if token == "(" {
                ops.push(token);
            } else if token == ")" {
                while ops.last().unwrap() != "(" {
                    self.calculate_head(&mut nums, &mut ops, &mut argcs)?;
                }
                ops.pop();
                if self
                    .operations
                    .contains_key(ops.last().unwrap_or(&"".to_string()))
                {
                    if let Some(Operation {
                        operation_type: OperationType::Function,
                        ..
                    }) = self.operations.get(ops.last().unwrap())
                    {
                        self.calculate_head(&mut nums, &mut ops, &mut argcs)?;
                    }
                }
            } else if let Some(operation) = self.operations.get(&token) {
                while self.get_priority(&token) <= self.get_priority(ops.last().unwrap())
                    && !(token == "^"
                        && self.get_priority(&token) == self.get_priority(ops.last().unwrap()))
                {
                    self.calculate_head(&mut nums, &mut ops, &mut argcs)?;
                }
                ops.push(token);
                if let OperationType::Function = operation.operation_type {
                    argcs.push(1);
                }
            } else {
                if token.to_lowercase() == "e" {
                    nums.push(std::f64::consts::E);
                    continue;
                } else if token.to_lowercase() == "pi" {
                    nums.push(std::f64::consts::PI);
                    continue;
                } else {
                    let num = token
                        .parse::<f64>()
                        .map_err(|_| "Invalid number".to_string())?;
                    nums.push(num);
                }
            }
        }
        Ok(nums[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculator1() {
        let calculator = Calculator::new();
        assert_eq!(calculator.calculate("3 + 5").unwrap(), 8.0);
    }
    #[test]
    fn test_calculator2() {
        let calculator = Calculator::new();
        assert_eq!(calculator.calculate("10 + 2 * 6").unwrap(), 22.0);
    }
    #[test]
    fn test_calculator3() {
        let calculator = Calculator::new();
        assert_eq!(calculator.calculate("100 * 2 + 12").unwrap(), 212.0);
    }
    #[test]
    fn test_calculator4() {
        let calculator = Calculator::new();
        assert_eq!(calculator.calculate("100 * (2 + 12 )").unwrap(), 1400.0);
    }
    #[test]
    fn test_calculator5() {
        let calculator = Calculator::new();
        assert_eq!(calculator.calculate("100 * (2 + 12 ) / 14").unwrap(), 100.0);
    }
    #[test]
    fn test_calculator6() {
        let calculator = Calculator::new();
        assert_eq!(calculator.calculate("sin(0) + cos(0)").unwrap(), 1.0);
    }
    #[test]
    fn test_calculator7() {
        let calculator = Calculator::new();
        assert_eq!(calculator.calculate("lg(100) + ln(e)").unwrap(), 3.0);
    }
    #[test]
    fn test_calculator8() {
        let calculator = Calculator::new();
        assert_eq!(calculator.calculate("sqrt(16) + abs(-5)").unwrap(), 9.0);
    }
    #[test]
    fn test_calculator9() {
        let calculator = Calculator::new();
        assert_eq!(
            calculator
                .calculate("114514*(sin(pi/2)+cos(0))-57257*2^2+(2410+ln(e))*(8302+3^3^1)")
                .unwrap(),
            20081219.0
        );
    }
}
