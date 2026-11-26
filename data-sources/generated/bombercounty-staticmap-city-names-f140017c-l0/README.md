# Bomber County StaticMap — City names

WorldWideView Rust data-source package for `arcgis.f140017cd41d.l0`.

ArcGIS FeatureServer layer 'City_names' from 'BomberCounty_StaticMap'. 100 years of military aviation in Lincolnshire from the First World War to the present day.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f140017cd41d401cbc54fc822998e1fe
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/BomberCounty_StaticMap/FeatureServer
- Layer: `City_names` (`esriGeometryPoint`)
- Owner: `ajskinner3`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
