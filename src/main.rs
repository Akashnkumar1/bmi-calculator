use std::io;

fn main() {

    println!("Hello, Welcome to BMI Calculator! ⚕️");

    loop {
        println!("Please input height in meters");
        let mut height = String::new();
        io::stdin().read_line(&mut height).expect("❌Failed to read line");

        let height = match height.trim().parse::<f64>() {
            Ok(height) => {height},
            _ => {0.0}
        };

        println!(" 🚶🏻Your height {} meters", height);

        println!("Please input weight in kg");

        let mut weight = String::new();
        io::stdin().read_line(&mut weight).expect("❌Failed to read line");

        let weight = match weight.trim().parse::<f64>() {
            Ok(weight) => weight,
            _ => {0.0}
        };

        println!("🏋🏻‍♂️Your weight {} Kg", weight);


        let bmi = bmi_calculator(height, weight);

        println!("Your BMI is {:.3}", bmi);

        let bmi_category = get_bmicategory(bmi);

        println!("🩺 BMI Category is {}", bmi_category);

    }
}

fn bmi_calculator(height: f64, weight: f64) -> f64 {
    weight/(height * height)
}

fn get_bmicategory(bmi: f64) -> String {
    if bmi < 18.5
    {
        String::from("Under Weight")
    }
    else if bmi >= 18.5 && bmi < 25.0
    {
        String::from("Normal Weight")
    }
    else if bmi > 25.0 && bmi < 30.0
    {
        String::from("Bold Weight")
    }
    else if bmi >= 30.0
    {
        String::from("Obesity Weight")
    }
    else{
        String::from("Out of Universe BMI")
    }

}