use llm_scripts::openai_query;
use std::fs::{self, File};
use std::io::prelude::*;
use dialoguer::Confirm;
use dotenv;
use std::env;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let recap_directory = env::var("RECAP_PATH").expect("RECAP_PATH must be set.");
    let index_directory = env::var("INDEX_PATH").expect("INDEX_PATH must be set.");

    // Get full transcript from last file in the directory
    let recap_folder_result = std::fs::read_dir(recap_directory);
    let recap_target_path = recap_folder_result.unwrap().last().unwrap().unwrap().path();
    let mut source = String::new();
    File::open(recap_target_path.as_path()).unwrap().read_to_string(&mut source).ok();
    let start_position = match source.find("## Full Transcript") {
        None => panic!("Transcript heading not found."),
        Some(position) => position
    };
    let transcript = &source[start_position..];
    
    // Get file categories from directory
    let index_folder_result = std::fs::read_dir(index_directory);
    let index_path = index_folder_result.unwrap();
    let mut full_index = String::new();
    for index_file in index_path {
        let mut index = String::new();
        File::open(index_file.unwrap().path()).unwrap().read_to_string(&mut index).ok();
        full_index.push_str(index.as_str());
    }

    // Build propmt
    let prompt = format!(
        "Below is an index of file categories. The user has built a system that uses a decimal classification
        system to organize files. This is a full index of categories identified by numerical IDs:
        \n\n
        {}
        \n\n\n\n\n
        Below is a transcription of a spoken recap session about the tasks completed in the last recap period, 
        which may contain notable events, developments, and plans that the user wants to be summarized:
        \n\n
        {}
        \n\n\n
        Based on the information given, please respond with three parts:
        1. A bulleted list summary of the recap audio.
        2. A bulleted list of reminders of records that should be filed in the current file categories.
        3. A bulleted list of future reminders or tasks with the dates mentioned in the transcription.
        \n\n
        Organize your reponse by using numbered, non-bold, non-italic, third-level headings in markdown.
        For example, your resonse should start like this:
        ### 1. Summary of the Recap Audio
        ", 
        full_index, transcript);
    
    // Send query
    let response = match openai_query(prompt.as_str()).await {
        Ok(response) => response,
        Err(e) => panic!("Error when sending query: {}", e)
    };

    // Build and write report
    let result = format!(
        "## Fleeting\n\n## Report\n\n{}\n\n{}",
        response, source
    );

    println!("{}",result);
    let confirmation = Confirm::new().with_prompt("\nReport generated. Do you want to write this report to file?").default(false).interact().unwrap();

    if confirmation {
        fs::write(recap_target_path.as_path(), result).ok();
        println!("Success. Report written to file.")
    } else {
        println!("Cancelled. Aborting.");
    }
    
}