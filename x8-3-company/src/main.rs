use std::io;
use std::collections::HashMap;

#[derive(Debug)]
struct Company {
    employees: HashMap::<String,Vec<String>>
}

impl Company
{
    fn new() -> Company
    {
        let c = Company{
            employees: HashMap::<String,Vec<String>>::new(),
        };
        return c
    }

    fn add_employee(&mut self, name: &str, dept: &str) -> ()
    {
        // if the department already exists, add a new employee to its vec
        for dep in self.employees.clone().keys()
        {
            if dept == dep {
                let e = self.employees.get_mut(dept).expect("fart");
                e.push(name.to_string());
                return
            }
        }

        // if the department does not exist, create it with the new employee
        self.employees.insert(dept.to_string(), vec!(name.to_string()));
    }

    fn print_department(&self, dept: &str) -> ()
    {
        let mut e = self.employees.get(dept).expect("Department does not exist").clone();
        e.sort();
        
        println!("The {dept} department consists of:");
        for employee in e
        {
            println!("{employee}");
        }
    }
}

fn main() {
    let mut company = Company::new();

    company.add_employee( "Alice", "Engineering",);
    company.add_employee( "Bob", "Accounting",);
    company.add_employee( "Celeste", "Logistics",);
    company.add_employee( "Dave", "Engineering",);
    company.add_employee("Alistair", "Logistics");
    company.print_department("Engineering");
    company.print_department("Logistics");


    println!("{:?}", company);
}
