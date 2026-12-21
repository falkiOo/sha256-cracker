# CLI SHA256-cracker
A simple CLI tool used to brute force SHA256 encryption.

## How to use:
1. Open `sha256-cracker.exe` or run the code manually with `cargo run --release`
2. `"wordlists"` folder is created automaticaly
3. Put lists of words or passwords in the folder (some linked below)
4. Run the program and enter the hash
5. The Programm will now search the hash with every word in the lists + addons
### Eco Mode:
A mode that throttles your CPU usage to about 80%, so you can do someting else at the same time!
- `sha256-cracker.exe`:
  - To use this feature you have to start the programm in an command promt
  ```
  .\sha256-cracker.exe --eco
  ```
- `cargo run --release`:
  - To use this feature you have to add "-- --eco" or "-- -e" to it
  ```
  cargo run --release -- --eco
  cargo run --release -- -e
  ```
  
## Example Repositorys:
- [SecList - Common-Credentials](https://github.com/danielmiessler/SecLists/tree/master/Passwords/Common-Credentials)
- [Top englisch-wordlists](https://github.com/david47k/top-english-wordlists)
- [rockyou.txt](https://github.com/RykerWilder/rockyou.txt)

**Notes:**  
  - The name of the list does not matter, its only important that it is in the `wordlists` folder directly
  - If you are in an non englisch region make sure to use lists of your language

**Example Outputs:**
```
Enter SHA-256 Hash: 5994471abb01112afcc18159f6cc74b4f511b99806da59b3caf5a9c173cacfc5
Hash found: 12345 (in 1.7287794ss)
```
```
Enter SHA-256 Hash: a3c447fa0051b02274feca238c30dae3ef149bd39282060a43b89f404fa1649b
Hash found: skeller9900 (in 43.4721168ss)
```
