# Farmers Markets (Giscob)

WorldWideView Rust data-source package for `arcgis.b0417e6fe42e.l0`.

ArcGIS FeatureServer layer 'FARMERS_MARKETS' from 'Farmers Markets'. Point feature representing locations of Farmers Markets in the City of Burlington

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b0417e6fe42e4a789d0452f4d06e8dc9
- Service: https://services1.arcgis.com/xbWF6o8qyXoMFa8L/arcgis/rest/services/FARMERS_MARKETS/FeatureServer
- Layer: `FARMERS_MARKETS` (`esriGeometryPoint`)
- Owner: `GISCOB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
