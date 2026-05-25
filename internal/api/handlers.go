package api

import (
	"encoding/json"
	"net/http"
	"strings"

	"github.com/gorilla/mux"
	"github.com/jensjohansen/kaicatalog/internal/db"
	"github.com/jensjohansen/kaicatalog/internal/models"
)

type API struct {
	DBName string
}

func (a *API) SearchEntries(w http.ResponseWriter, r *http.Request) {
	q := r.URL.Query().Get("q")
	category := r.URL.Query().Get("category")
	tag := r.URL.Query().Get("tag")

	entries, err := db.GetEntries(a.DBName)
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}

	filtered := entries
	if q != "" || category != "" || tag != "" {
		filtered = []models.McpCatalogEntry{}
		for _, e := range entries {
			match := true
			if category != "" && e.Spec.Category != category {
				match = false
			}
			if tag != "" {
				tagMatch := false
				for _, t := range e.Spec.Tags {
					if t == tag {
						tagMatch = true
						break
					}
				}
				if !tagMatch {
					match = false
				}
			}
			// Simple keyword match
			if q != "" {
				content := e.Metadata.Name + " " + e.Spec.DisplayName + " " + e.Spec.Description
				// In a real app, use a more robust search or the DB
				// For Milestone 1, this simple string check is fine
				// We'll move to RethinkDB filtering in Milestone 2
				match = match && (contains(content, q))
			}

			if match {
				filtered = append(filtered, e)
			}
		}
	}

	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(filtered)
}

func contains(s, substr string) bool {
	return strings.Contains(strings.ToLower(s), strings.ToLower(substr))
}

func (a *API) GetEntry(w http.ResponseWriter, r *http.Request) {
	vars := mux.Vars(r)
	id := vars["id"]

	entry, err := db.GetEntryByID(a.DBName, id)
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}

	if entry == nil {
		http.NotFound(w, r)
		return
	}

	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(entry)
}

func (a *API) GetManifest(w http.ResponseWriter, r *http.Request) {
	vars := mux.Vars(r)
	id := vars["id"]

	entry, err := db.GetEntryByID(a.DBName, id)
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}

	if entry == nil || entry.Manifest == "" {
		http.NotFound(w, r)
		return
	}

	w.Header().Set("Content-Type", "text/yaml")
	w.Write([]byte(entry.Manifest))
}
