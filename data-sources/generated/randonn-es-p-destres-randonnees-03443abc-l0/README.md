# Randonnées pédestres — randonnees

WorldWideView Rust data-source package for `arcgis.03443abce12d.l0`.

ArcGIS FeatureServer layer 'randonnees' from 'Randonnées pédestres'. Les randonnées pédestres sur le territoire de Tours Métropole Val de Loire

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03443abce12d45dd8041574c508f136e
- Service: https://services8.arcgis.com/enkMZ7Ek7MAnLs9b/arcgis/rest/services/randonnees/FeatureServer
- Layer: `randonnees` (`esriGeometryPolyline`)
- Owner: `admtoursmetropole`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
