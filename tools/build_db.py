#!/usr/bin/env python3
"""Build poems.db from شیعرەکان.zip  (usage: build_db.py شیعرەکان.zip out.db)"""
import sys, zipfile, sqlite3, re, os

def norm(s):
    s = re.sub(r'[\u064B-\u0652\u0640\u200c\u200d]', '', s)
    for a, b in (('ي','ی'),('ى','ی'),('ێ','ی'),('ك','ک'),('ه','ە'),('ھ','ە'),('ة','ە'),('ۀ','ە'),('ؤ','و'),('ۆ','و')):
        s = s.replace(a, b)
    return s.lower()

DIG = str.maketrans('٠١٢٣٤٥٦٧٨٩۰۱۲۳۴۵۶۷۸۹', '01234567890123456789')

def main(zp, out):
    if os.path.exists(out): os.remove(out)
    db = sqlite3.connect(out)
    db.executescript("""
    CREATE TABLE poets(id INTEGER PRIMARY KEY, name TEXT UNIQUE, npoems INTEGER);
    CREATE TABLE books(id INTEGER PRIMARY KEY, poet_id INTEGER, name TEXT, npoems INTEGER);
    CREATE TABLE poems(id INTEGER PRIMARY KEY, book_id INTEGER, poet_id INTEGER, num INTEGER,
                       title TEXT, about TEXT, body TEXT, s TEXT);
    CREATE INDEX poems_book ON poems(book_id, num);
    """)
    z = zipfile.ZipFile(zp)
    poets, books = {}, {}
    rows = []
    for i in z.infolist():
        if i.is_dir() or i.filename.endswith('.html'): continue
        parts = i.filename.split('/')
        if len(parts) != 4: continue
        _, poet, book, fn = parts
        m = re.match(r'^([\d٠-٩۰-۹]+)\.\s*(.*)$', fn)
        num = int(m.group(1).translate(DIG)) if m else 0
        raw = z.read(i).decode('utf8', 'replace').replace('\r', '')
        head, _, body = raw.partition('\n\n')
        title, about = (m.group(2) if m else fn), ''
        for line in head.split('\n'):
            if line.startswith('سەرناو:'): title = line.split(':', 1)[1].strip()
            elif line.startswith('لەبارەی شیعر:'): about = line.split(':', 1)[1].strip()
        body = body.strip()
        if poet not in poets: poets[poet] = len(poets) + 1
        if (poet, book) not in books: books[(poet, book)] = len(books) + 1
        rows.append((books[(poet, book)], poets[poet], num, title, about, body, norm(title + '\n' + body)))
    rows.sort(key=lambda r: (r[0], r[2]))
    db.executemany("INSERT INTO poems(book_id,poet_id,num,title,about,body,s) VALUES(?,?,?,?,?,?,?)", rows)
    db.executemany("INSERT INTO poets(id,name) VALUES(?,?)", [(v, k) for k, v in poets.items()])
    db.executemany("INSERT INTO books(id,poet_id,name) VALUES(?,?,?)", [(v, poets[k[0]], k[1]) for k, v in books.items()])
    db.execute("UPDATE books SET npoems=(SELECT COUNT(*) FROM poems WHERE book_id=books.id)")
    db.execute("UPDATE poets SET npoems=(SELECT COUNT(*) FROM poems WHERE poet_id=poets.id)")
    db.commit(); db.execute("VACUUM"); db.close()
    print(len(poets), "poets", len(books), "books", len(rows), "poems")

main(sys.argv[1], sys.argv[2])
