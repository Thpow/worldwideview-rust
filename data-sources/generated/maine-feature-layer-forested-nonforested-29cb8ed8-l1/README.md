# Maine — Forested/Nonforested

WorldWideView Rust data-source package for `arcgis.29cb8ed85a42.l1`.

ArcGIS FeatureServer layer 'Forested/Nonforested' from 'Maine Feature Layer'. Feature layer with various estimates to be used in Forests of Maine 2018 5-year report.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29cb8ed85a424e3d95e82ea834f431b6
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Maine_Feature_Layer/FeatureServer
- Layer: `Forested/Nonforested` (`esriGeometryPoint`)
- Owner: `USFS_NRS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
