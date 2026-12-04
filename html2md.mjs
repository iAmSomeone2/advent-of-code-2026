const ARTICLE_PATTERN = /<article class="day-desc">(?<content>.*?)<\/article>/gms;
const TITLE_PATTERN = /<h2>(?<title>.*?)<\/h2>/dgms;

class Html2Md {
    /**
     * @type {string | null}
     */
    #title = null;

    /**
     * @type {string | null}
     */
    #partOne = null;

    /**
     * @type {string | null}
     */
    #partTwo = null;

    /**
     * 
     * @param {string} html the original HTML as a string
     */
    constructor(html) {
        // Retrieve both challenge parts
        let article;
        let count = 0;
        while ((article = ARTICLE_PATTERN.exec(html)) !== null && count < 2) {
            const part = article.groups?.["content"] ?? "{PART_EMPTY}";
            switch (count) {
                case 0:
                    this.#partOne = part;
                    break;
                case 1:
                    this.#partTwo = part;
                    break;
                default:
                    console.error("We shouldn't be here!");
                    break;
            }
            count += 1;
        }

        // Get title from #partOne
        const titleMatch = TITLE_PATTERN.exec(this.#partOne);
        this.#title = titleMatch?.groups?.["title"] ?? null;

        // remove the title match from part one
        let titleIndices;
        if ((titleIndices = titleMatch?.indices) !== undefined) {
            const [start, end] = titleIndices.at(0) ?? [0, 0];
            const p1Start = this.#partOne.substring(0, start);
            const p1End = this.#partOne.substring(end);
            this.#partOne = p1Start + p1End;
        }
    }

    /**
     * @returns {string} Markdown text generated from the input HTML
     */
    writeMd() {
        let md = this.#title ? `# ${this.#title}\n\n` : "";
        if (this.#partOne !== null) {
            md += `${this.#partOne}\n\n`;
        }
        if (this.#partTwo !== null) {
            md += `${this.#partTwo}\n`;
        }
        return md;
    }
}

/**
 * Converts an Advent of Code challenge prompt from HTML to Markdown
 * 
 * @param {string} html HTML text as received from Advent of Code
 * @returns {string} the challenge HTML converted to Markdown
 */
function html2md(html) {
    const document = new Html2Md(html);
    return document.writeMd();
}

export default html2md;