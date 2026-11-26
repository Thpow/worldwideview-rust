# Earthquakes (jpedderDRP)

WorldWideView Rust data-source package for `arcgis.156ed6da5971.l0`.

ArcGIS FeatureServer layer 'LiveFeeds.DBO.Earthquakes' from 'Earthquakes'. test

- ArcGIS item: https://www.arcgis.com/home/item.html?id=156ed6da597141bda7baade259dcced2
- Service: https://services.arcgis.com/DO4gTjwJVIJ7O9Ca/arcgis/rest/services/Earthquakes/FeatureServer
- Layer: `LiveFeeds.DBO.Earthquakes` (`esriGeometryPoint`)
- Owner: `jpedderDRP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
