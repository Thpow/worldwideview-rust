# AW Public Data Hosted — Storm Ponds

WorldWideView Rust data-source package for `arcgis.e87768b41200.l0`.

ArcGIS FeatureServer layer 'Storm Ponds' from 'AWPublicData_Hosted'. Aurora Water public data layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e87768b412004c7183284b7fbff119ca
- Service: https://services3.arcgis.com/0Va1ID99NSrNyyPX/arcgis/rest/services/AWPublicData_Hosted/FeatureServer
- Layer: `Storm Ponds` (`esriGeometryPoint`)
- Owner: `Water_Shared`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
