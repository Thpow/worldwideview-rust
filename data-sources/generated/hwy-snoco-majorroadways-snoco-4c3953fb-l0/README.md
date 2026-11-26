# HWY SnoCo — Major Roadways SnoCo

WorldWideView Rust data-source package for `arcgis.4c3953fb618a.l0`.

ArcGIS FeatureServer layer 'MajorRoadways_SnoCo' from 'HWY_SnoCo'. This dataset represents road centerlines (RCLs) for all named streets and private driveways in Snohomish County for use in the Washington State Next Generation 911 (NG911) program to support emergency call routing.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c3953fb618a4f2782a0a681513b53ef
- Service: https://services7.arcgis.com/JL4XvjbjMVWH4R8h/arcgis/rest/services/HWY_SnoCo/FeatureServer
- Layer: `MajorRoadways_SnoCo` (`esriGeometryPolyline`)
- Owner: `esexton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
