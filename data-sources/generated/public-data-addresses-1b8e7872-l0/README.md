# Public Data — addresses

WorldWideView Rust data-source package for `arcgis.1b8e7872537f.l0`.

ArcGIS FeatureServer layer 'addresses' from 'Public_Data'. County GIS data made available for the public to download and use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b8e7872537f4ea5bcfb98193b3c2be4
- Service: https://services1.arcgis.com/m0cnLGKdhwao8WvM/arcgis/rest/services/Public_Data/FeatureServer
- Layer: `addresses` (`esriGeometryPoint`)
- Owner: `ColletonGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
