# Inundation — Stream Gauges

WorldWideView Rust data-source package for `arcgis.de544e1b5971.l871`.

ArcGIS FeatureServer layer 'Stream Gauges' from 'Inundation'. Inundation for Scene Layer

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de544e1b59714b76a95a858ec9be8482
- Service: https://services5.arcgis.com/iJ6DPCVBtManqbJU/arcgis/rest/services/Inundation/FeatureServer
- Layer: `Stream Gauges` (`esriGeometryPoint`)
- Owner: `jomoore_Pearland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
