# Local Assistance Centers (Public) — Point layer

WorldWideView Rust data-source package for `arcgis.b2093d1ecae9.l0`.

ArcGIS FeatureServer layer 'Point layer' from 'Local Assistance Centers (Public)'. A public view of post-emergency Local Assistance Centers (Editing) where the Status field is defined as "Open" in the view definition.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2093d1ecae9488ba75905f85c1adeb2
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/Local_Assistance_Centers_(public)/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `eocgisfc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
