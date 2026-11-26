# Baltimore Forest Patches

WorldWideView Rust data-source package for `arcgis.5192f89d7c55.l5`.

ArcGIS FeatureServer layer 'Baltimore Forest Patches' from 'Baltimore Forest Patches'. Forest patches of Baltimore City created from 2017/18 urban tree canopy map using high-resolution LiDAR and NAIP imagery

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5192f89d7c55444ba3a4933e014c9eb8
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Baltimore_Patch_Statistics_Numeric/FeatureServer
- Layer: `Baltimore Forest Patches` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
