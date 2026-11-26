# Maryland Public Use Airports — Airports (MD), Public Use

WorldWideView Rust data-source package for `arcgis.689aa532e44c.l0`.

ArcGIS FeatureServer layer 'Airports (MD), Public Use' from 'Maryland Public Use Airports'. Airports in the state of Maryland that permit public use. Data from the Maryland Department of Transportation, Maryland Aviation Administration: https://marylandaviation.com/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=689aa532e44c4e43a2b16caa8a0cce70
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/Maryland_Public_Use_Airports/FeatureServer
- Layer: `Airports (MD), Public Use` (`esriGeometryPoint`)
- Owner: `andrew.bernish`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
