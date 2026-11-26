# Streets — GDBA Transportation streets 911 (SnocoGIS)

WorldWideView Rust data-source package for `arcgis.64e99e56e6e7.l0`.

ArcGIS FeatureServer layer 'GDBA_TRANSPORTATION__streets_911' from 'Streets'. This dataset represents road centerlines (RCLs) for all named streets and private driveways in Snohomish County for use in the Washington State Next Generation 911 (NG911) program to support emergency call routing. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64e99e56e6e745ee87bf473e37229bce
- Service: https://services6.arcgis.com/z6WYi9VRHfgwgtyW/arcgis/rest/services/Streets/FeatureServer
- Layer: `GDBA_TRANSPORTATION__streets_911` (`esriGeometryPolyline`)
- Owner: `SnocoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
