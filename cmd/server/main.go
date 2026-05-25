package main

import (
	"fmt"
	"io/ioutil"
	"log"
	"net/http"
	"os"
	"path/filepath"

	"github.com/gorilla/mux"
	"github.com/jensjohansen/kaicatalog/internal/api"
	"github.com/jensjohansen/kaicatalog/internal/db"
	"github.com/jensjohansen/kaicatalog/internal/models"
	"github.com/joho/godotenv"
	"gopkg.in/yaml.v3"
)

func main() {
	godotenv.Load()

	dbAddr := os.Getenv("RETHINKDB_ADDR")
	if dbAddr == "" {
		dbAddr = "localhost:28015"
	}

	dbName := os.Getenv("RETHINKDB_DB")
	if dbName == "" {
		dbName = "kaicatalog"
	}

	port := os.Getenv("PORT")
	if port == "" {
		port = "8080"
	}

	err := db.Init(dbAddr, dbName)
	if err != nil {
		log.Fatalf("failed to initialize database: %v", err)
	}

	// Bootstrap local catalog
	err = bootstrapCatalog(dbName, "./catalog")
	if err != nil {
		log.Printf("Warning: catalog bootstrap failed: %v", err)
	}

	a := &api.API{DBName: dbName}
	r := mux.NewRouter()

	r.HandleFunc("/api/v1/catalog/search", a.SearchEntries).Methods("GET")
	r.HandleFunc("/api/v1/catalog/entries/{id}", a.GetEntry).Methods("GET")
	r.HandleFunc("/api/v1/catalog/entries/{id}/manifest", a.GetManifest).Methods("GET")

	log.Printf("KaiCatalog API starting on port %s...", port)
	log.Fatal(http.ListenAndServe(":"+port, r))
}

func bootstrapCatalog(dbName, catalogPath string) error {
	return filepath.Walk(catalogPath, func(path string, info os.FileInfo, err error) error {
		if err != nil {
			return err
		}

		if !info.IsDir() && info.Name() == "catalog.yaml" {
			data, err := ioutil.ReadFile(path)
			if err != nil {
				return err
			}

			var entry models.McpCatalogEntry
			err = yaml.Unmarshal(data, &entry)
			if err != nil {
				return fmt.Errorf("failed to unmarshal %s: %w", path, err)
			}

			// Use name as ID for deterministic upsert
			entry.ID = entry.Metadata.Name

			// Load manifest if it exists
			manifestPath := filepath.Join(filepath.Dir(path), "kmcp-manifest.yaml")
			if _, err := os.Stat(manifestPath); err == nil {
				manifestData, err := ioutil.ReadFile(manifestPath)
				if err == nil {
					entry.Manifest = string(manifestData)
				}
			}

			err = db.UpsertEntry(dbName, entry)
			if err != nil {
				return fmt.Errorf("failed to upsert %s: %w", entry.Metadata.Name, err)
			}

			log.Printf("Bootstrapped catalog entry: %s", entry.Metadata.Name)
		}

		return nil
	})
}
