#!/usr/bin/env node

import fs from "node:fs/promises";
import path from "node:path";
import { loadEnvFile } from "node:process";

/**
 * 
 * @param {number} day Index of day for AoC challenge
 * @returns {number | null} if `day` is in range, returns the `Math.floor(day)`; otherwise, returns `null. 
 */
function normalizeDay(day) {
    if (!Number.isSafeInteger(day) || day <= 0 || day >= 26) {
        return null;
    }
    return Math.floor(day);
}

/**
 * @typedef {Object} Config Parsed and validated CLI arguments
 * 
 * @property {number} day AoC challenge day number (required)
 */

/**
 * @returns {Config} The parsed and validated CLI arguments
 * @throws when `process.argv` does not contain required arguments
 */
function parseArgs() {
    const [rawDay, ...rest] = process.argv.slice(2);
    const day = normalizeDay(Number.parseInt(rawDay));
    if (day === null) {
        throw new Error(`expected a number in the range [1,25]; got "${rawDay}" instead`);
    }

    return {
        day
    };
}

/**
 * Check if file exists and is readable
 * 
 * @remarks Doesn't check file content
 * 
 * @param {import("node:fs").PathLike} path 
 * @returns {boolean} `true` if the file exists and is readable; otherwise, returns `false`.
 */
async function hasFile(path) {
    try {
        await fs.access(path, fs.constants.R_OK);
    } catch (reason) {
        return false;
    }
    return true;
}

class Initializer {
    static #basePath = "https://adventofcode.com/2026/";

    /** 
     * Base configuration for fetch requests
     * @type {RequestInit}
     */
    #fetchConfig;

    /**
     * @type {number}
     */
    #day;

    /**
     * The target day
     */
    get day() {
        return this.#day;
    }

    /**
     * Path to the target day's directory
     * @type {string | null}
     */
    #dayDirPath = null;

    constructor() {
        const args = parseArgs();
        this.#day = args.day;

        this.#fetchConfig = {
            method: "GET",
            headers: {
                "Cookie": process.env["AOC_SESSION_COOKIE"],
                "User-Agent": "AoC 2026 Initializer",
            }
        };
    }

    /**
     * 
     * @returns {Promise<string>} resolves to the path of the given day's directory if was created or already exists and can be written to.
     */
    async #ensureDayDir() {
        if (this.#dayDirPath) return this.#dayDirPath;

        let dayStr = this.#day.toString();
        dayStr = "day" + (this.#day < 10 ? `0${dayStr}` : dayStr);
        const dayPath = path.join(".", dayStr);

        const dirExists = await (async () => {
            let dirStat;
            try {
                dirStat = await fs.stat(dayPath);
            } catch {
                return false;
            }

            if (!dirStat.isDirectory()) return false;
            try {
                await fs.access(dayPath, fs.constants.W_OK | fs.constants.R_OK | fs.constants.X_OK);
            } catch (reason) {
                console.warn(`Day directory, "${dayPath}", exists but is not accessible!`);
                throw reason;
            }
            return true;
        })();

        if (!dirExists) {
            await fs.mkdir(dayPath);
        }

        this.#dayDirPath = dayPath;
        return dayPath;
    }

    /**
     * Fetch the day's challenge
     */
    async getChallengeFile() {
        const dayDir = await this.#ensureDayDir();
        const challengePath = path.join(dayDir, `${this.#day}.html`);

        // if (hasFile(challengePath)) return; // Nothing to do.

        const challengeUrl = new URL(`./day/${this.#day}#part2`, Initializer.#basePath);
        const config = globalThis.structuredClone(this.#fetchConfig);
        config.headers = {
            ...config.headers,
            "Accept": "text/html,q=1.0;text/plain,q=0.1;text/*"
        }

        const response = await fetch(challengeUrl, config);
        if (!response.ok) {
            throw new Error("Challenge download failed!", { cause: response.statusText });
        }

        await fs.writeFile(challengePath, response.body);
    }

    /**
     * 
     * @returns {Promise<void>}
     */
    async getInput() {
        const dayDir = await this.#ensureDayDir();
        const inputDataPath = path.join(dayDir, "input.txt");

        // if (hasFile(inputDataPath)) return; // Nothing to do.

        const inputDataUrl = new URL(`./day/${this.#day}/input`, Initializer.#basePath);
        const config = globalThis.structuredClone(this.#fetchConfig);
        config.headers = {
            ...config.headers,
            "Accept": "text/plain,q=1.0;text/*,q=0.8;*/*"
        };

        const response = await fetch(inputDataUrl, config);
        if (!response.ok) {
            throw new Error("Input download failed!", { cause: response.statusText });
        }

        await fs.writeFile(inputDataPath, response.body);
    }
}


if (import.meta.main) {
    // Entry point
    loadEnvFile();

    const initializer = new Initializer();
    console.log("Downloading challenge info...");
    await initializer.getChallengeFile();

    console.log("Downloading challenge input data...");
    await initializer.getInput();
}
