import { DatabaseSync } from 'node:sqlite';

const db = new DatabaseSync('storage/app/database.sqlite');
const tables = db
    .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY 1")
    .all()
    .map((row) => row.name);
console.log(tables.join('\n'));

const hasMails = tables.includes('mails');
const hasMail = tables.includes('mail');
if (!hasMails) {
    db.exec(`
        CREATE TABLE mails (
            id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
            from_id INTEGER NOT NULL,
            to_id INTEGER NOT NULL,
            sent_at INTEGER NOT NULL DEFAULT 0,
            read INTEGER NOT NULL DEFAULT 0,
            title VARCHAR NOT NULL,
            body TEXT,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE INDEX mails_from_id_index ON mails (from_id);
        CREATE INDEX mails_to_id_index ON mails (to_id);
    `);
    if (hasMail) {
        db.exec(
            `INSERT INTO mails (id, from_id, to_id, sent_at, read, title, body, created_at, updated_at)
             SELECT id, from_id, to_id, sent_at, read, title, body, created_at, updated_at FROM mail`,
        );
        console.log('copied mail -> mails');
    } else {
        console.log('created empty mails');
    }
} else {
    console.log('mails already present');
}
db.close();
