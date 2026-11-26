# Volcanoes

WorldWideView Rust data-source package for `arcgis.6dacc0969658.l0`.

ArcGIS FeatureServer layer 'Volcanoes' from 'Volcanoes'. Volcano locations and their type around Howe Sound. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6dacc0969658432686dfd285875beb5c
- Service: https://services9.arcgis.com/rLkpFp1GxgPDr9HL/arcgis/rest/services/Volcanoes/FeatureServer
- Layer: `Volcanoes` (`esriGeometryPoint`)
- Owner: `dsfgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
