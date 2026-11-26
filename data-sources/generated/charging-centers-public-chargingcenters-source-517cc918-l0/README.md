# Charging Centers Public — Charging Centers Source

WorldWideView Rust data-source package for `arcgis.517cc91838e3.l0`.

ArcGIS FeatureServer layer 'ChargingCenters_Source' from 'Charging Centers Public'. Charging centers set up by local partners to temporarily deal with effects caused by power affecting incidents. Data is provided by local partners and Marion County, maintained by MCEM.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=517cc91838e34163b10f9be4314b40ce
- Service: https://services1.arcgis.com/sYGZnQPdJ0azuLyn/arcgis/rest/services/Charging_Centers_Public/FeatureServer
- Layer: `ChargingCenters_Source` (`esriGeometryPoint`)
- Owner: `acrateau@mc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
