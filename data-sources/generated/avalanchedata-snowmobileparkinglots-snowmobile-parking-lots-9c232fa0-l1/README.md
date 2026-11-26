# Avalanche Data Snowmobile Parking Lots

WorldWideView Rust data-source package for `arcgis.9c232fa0b79a.l1`.

ArcGIS FeatureServer layer 'Snowmobile_Parking_Lots' from 'AvalancheData_SnowmobileParkingLots'. Idaho Department of Parks and Recreation Snowmobile Parking Lots

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c232fa0b79a4fc4b0ded536f313ece3
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/AvalancheData_SnowmobileParkingLots/FeatureServer
- Layer: `Snowmobile_Parking_Lots` (`esriGeometryPoint`)
- Owner: `28172015100706218614401_usfs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
