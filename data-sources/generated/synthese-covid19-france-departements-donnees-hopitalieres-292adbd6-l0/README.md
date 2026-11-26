# Synthese Covid19 France — Departements Donnees Hopitalieres

WorldWideView Rust data-source package for `arcgis.292adbd6c620.l0`.

ArcGIS FeatureServer layer 'Departements_Donnees_Hopitalieres' from 'Synthese_Covid19_France'. Cette Géodatabase ArcGIS contient les informations de Santé Publique France concernant les hospitalisations et le suivi des patients touchés par l’épidémie du Covid-19

- ArcGIS item: https://www.arcgis.com/home/item.html?id=292adbd6c6204099be8a50308cfd26a8
- Service: https://services1.arcgis.com/5PzxEwuu4GtMhqQ6/arcgis/rest/services/Synthese_Covid19_France/FeatureServer
- Layer: `Departements_Donnees_Hopitalieres` (`esriGeometryPolygon`)
- Owner: `glavenu_mapthenews`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
