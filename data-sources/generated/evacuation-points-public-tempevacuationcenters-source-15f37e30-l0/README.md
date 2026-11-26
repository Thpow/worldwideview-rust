# Evacuation Points Public — Temp Evacuation Centers Source

WorldWideView Rust data-source package for `arcgis.15f37e302d99.l0`.

ArcGIS FeatureServer layer 'TempEvacuationCenters_Source' from 'Evacuation Points Public'. Temporary evacuation centers set up by Marion County and local partners to provide shelter to those whose residence has been compromised by an incident. Maintained by MCEM.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=15f37e302d99438195987546158bdb0c
- Service: https://services1.arcgis.com/sYGZnQPdJ0azuLyn/arcgis/rest/services/Temporary_Evacuation_Centers_Public/FeatureServer
- Layer: `TempEvacuationCenters_Source` (`esriGeometryPoint`)
- Owner: `acrateau@mc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
