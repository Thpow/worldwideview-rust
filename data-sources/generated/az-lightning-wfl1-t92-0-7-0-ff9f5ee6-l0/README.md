# AZ Lightning — T92 0 7 0

WorldWideView Rust data-source package for `arcgis.ff9f5ee61843.l0`.

ArcGIS FeatureServer layer 'T92_0_7_0' from 'AZ_Lightning_WFL1'. Kernel density and graduated symbol analysis of lightning strike data from 1992-1995 near Phoenix, AZ. Clipped 2021 NLCD and 30m DEM added for further context.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff9f5ee618434a40b7c8eb0ed4919b27
- Service: https://services1.arcgis.com/44C95LOqZjbh8Row/arcgis/rest/services/AZ_Lightning_WFL1/FeatureServer
- Layer: `T92_0_7_0` (`esriGeometryPoint`)
- Owner: `Bianca.Kumar@du.edu_dugis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
