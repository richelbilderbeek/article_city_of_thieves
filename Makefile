all: docs/article.pdf

docs/article.pdf: docs/simplified_example.png $(wildcard docs/*.md) create_pdf.sh
	./create_pdf.sh

docs/simplified_example.png: create_pngs_from_dots.sh
	./create_pngs_from_dots.sh
