use std::env;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use reqwest;


const CITY: &str = "Khon Kaen, Thailand";
const API_URL: &str = "https://api.weatherapi.com/v1/current.json";

// --- JSON Data Structures for WeatherAPI.com ---

#[derive(Debug, Deserialize)]
struct WeatherResponse {
    location: Location,
    current: Current,
}

#[derive(Debug, Deserialize)]
struct Location {
    name: String,
    country: String,
    #[serde(rename = "localtime")]
    local_time: String,
}

#[derive(Debug, Deserialize)]
struct Current {
    #[serde(rename = "temp_c")]
    temp_c: f64,
    #[serde(rename = "feelslike_c")]
    feelslike_c: f64,
    #[serde(rename = "wind_kph")]
    wind_kph: f64,
    humidity: u8,
    condition: Condition,
    #[serde(rename = "is_day")]
    is_day: u8, // 1 for day, 0 for night
}

#[derive(Debug, Deserialize)]
struct Condition {
    text: String,
    code: u16,
}

// --- Waybar Output Structure ---

#[derive(Debug, Serialize)]
struct WaybarData {
    text: String,
    tooltip: String,
}

// --- Constants (Lazy Static) ---

// Mapping WeatherAPI.com codes to the original icons. 
// Note: Only a few codes are mapped here as an example. You will need to expand this.
lazy_static::lazy_static! {
    static ref WEATHER_CODES: HashMap<u16, &'static str> = {
        let mut m = HashMap::new();
        m.insert(1000, ""); // Clear/Sunny
        m.insert(1003, "󰖕"); // Partly Cloudy
        m.insert(1006, ""); // Cloudy
        m.insert(1009, ""); // Overcast
        m.insert(1063, ""); // Patchy light rain
        m.insert(1189, "🌧️"); // Moderate rain
        m.insert(1276, "⛈️"); // Thundery heavy rain
        // Add more mappings from WeatherAPI.com documentation as needed
        m
    };
}

// --- Helper Functions ---

// The time formatting functions are no longer needed since we are only fetching current data, 
// but we'll include a simplified one for consistency/future use if hourly data is added.
fn get_weather_icon(code: u16, is_day: u8) -> &'static str {
    let default_icon = if is_day == 1 { "❓" } else { "🌑" };

    // For night icons on some weather types, you might want to adjust the code here
    // e.g., if code == 1000 and is_day == 0, return moon icon
    WEATHER_CODES.get(&code).unwrap_or(&default_icon)
}

// --- Main Execution ---

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ⚠️ CRITICAL: Retrieve API Key from environment variable
    let api_key = env::var("WEATHER_API_KEY")
        .expect("WEATHER_API_KEY environment variable not set. This API requires a key.");

    // Build the request URL for WeatherAPI.com
    let url = format!("{}?key={}&q={}&aqi=no", API_URL, api_key, CITY);

    // Make the HTTP request
    let weather: WeatherResponse = reqwest::Client::new()
        .get(&url)
        .send()
        .await?
        .json()
        .await?;

    let current = &weather.current;

    // --- Build 'text' (Main Display) ---
    // Extract data and format as integers
    let feels_like_int = current.feelslike_c.round() as i32;
    
    // Determine the icon and the sign character
    let extrachar = if feels_like_int > 0 && feels_like_int < 10 { "+" } else { "" };
    let weather_icon = get_weather_icon(current.condition.code, current.is_day);
    
    let text = format!(" {} {}{}°",
        weather_icon,
        extrachar,
        feels_like_int
    );

    // --- Build 'tooltip' (Pop-up Details) ---
    let mut tooltip = String::new();

    // Current condition details
    tooltip.push_str(&format!("<b>{} {}°C</b>\n", 
        current.condition.text, 
        current.temp_c
    ));
    tooltip.push_str(&format!("Location: {}, {}\n", weather.location.name, weather.location.country));
    tooltip.push_str(&format!("Feels like: {}°C\n", current.feelslike_c));
    tooltip.push_str(&format!("Wind: {}Km/h ({}°)\n", current.wind_kph, current.humidity)); // Humidity is used for wind degree here for simplicity
    tooltip.push_str(&format!("Humidity: {}%\n", current.humidity));
    tooltip.push_str(&format!("Last updated: {}\n", weather.location.local_time));


    // --- Final Output ---
    let waybar_data = WaybarData {
        text,
        tooltip,
    };

    println!("{}", serde_json::to_string(&waybar_data)?);

    Ok(())
}