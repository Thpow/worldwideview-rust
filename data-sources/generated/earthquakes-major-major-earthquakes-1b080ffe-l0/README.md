# Earthquakes (Major) — Major Earthquakes

WorldWideView Rust data-source package for `arcgis.1b080ffea0cf.l0`.

ArcGIS FeatureServer layer 'Major_Earthquakes' from 'Earthquakes (Major)'. Explore major (magnitude of 7.0 or higher) global earthquakes between 1950-2023 filtered from the United States Geological Survey (USGS) Earthquake Catalog.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b080ffea0cf4b408ff9b5a741fc92fd
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/Major_Earthquakes_2_view/FeatureServer
- Layer: `Major_Earthquakes` (`esriGeometryPoint`)
- Owner: `sappleton_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
