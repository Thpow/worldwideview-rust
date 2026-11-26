# Capstone — GNP

WorldWideView Rust data-source package for `arcgis.088d25121558.l17`.

ArcGIS FeatureServer layer 'GNP' from 'Capstone'. Glaciers/Years

- ArcGIS item: https://www.arcgis.com/home/item.html?id=088d251215584b878bfba7938e5adfcc
- Service: https://services.arcgis.com/3xOwF6p0r7IHIjfn/arcgis/rest/services/Capstone/FeatureServer
- Layer: `GNP` (`esriGeometryPolygon`)
- Owner: `dosh0005_uok`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
