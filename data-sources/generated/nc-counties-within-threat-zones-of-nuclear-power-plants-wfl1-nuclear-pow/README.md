# NC Counties within Threat Zones of Nuclear Power Plants

WorldWideView Rust data-source package for `arcgis.11cf1e576bb9.l0`.

ArcGIS FeatureServer layer 'Nuclear Power Plants' from 'NC Counties within Threat Zones of Nuclear Power Plants_WFL1'. This map shows which North Carolina counties are within the 10-mile Emergency Planning Zone (EPZ) or 50-mile Broader Threat Zones of nuclear power plants located in North Carolina and bordering states.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=11cf1e576bb943318434eea543abf75a
- Service: https://services2.arcgis.com/sJvSsHKKEOKRemAr/arcgis/rest/services/NC_Counties_within_Threat_Zones_of_Nuclear_Power_Plants_WFL1/FeatureServer
- Layer: `Nuclear Power Plants` (`esriGeometryPoint`)
- Owner: `SCHWEITZERA23_ECU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
