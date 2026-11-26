# Building Address Points — GDBA Buildings address 911

WorldWideView Rust data-source package for `arcgis.3c07edee19f1.l0`.

ArcGIS FeatureServer layer 'GDBA_BUILDINGS__address_911' from 'Building Address Points'. This dataset represents the location of site structure address points (SSAPs) for officially and unofficially addressed buildings and similar structures in Snohomish County that could be reported to 911 for the purpose of emergency call routing. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c07edee19f142d2926dc1f7e4efc474
- Service: https://services6.arcgis.com/z6WYi9VRHfgwgtyW/arcgis/rest/services/Building_Address_Points/FeatureServer
- Layer: `GDBA_BUILDINGS__address_911` (`esriGeometryPoint`)
- Owner: `SnocoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
