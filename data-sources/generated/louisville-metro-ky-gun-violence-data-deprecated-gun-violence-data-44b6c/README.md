# Louisville Metro KY - Gun Violence Data

WorldWideView Rust data-source package for `arcgis.44b6c06b0601.l0`.

ArcGIS FeatureServer layer 'Gun_Violence_Data' from 'Louisville Metro KY - Gun Violence Data Deprecated'. Gun Violence within Jefferson County - this data is used to make the public aware of what is going on in their communities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44b6c06b060147448046f956a311da69
- Service: https://services1.arcgis.com/79kfd2K6fskCAkyg/arcgis/rest/services/Gun_Violence_Data/FeatureServer
- Layer: `Gun_Violence_Data` (`esriGeometryPoint`)
- Owner: `LouisvilleMetro`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
