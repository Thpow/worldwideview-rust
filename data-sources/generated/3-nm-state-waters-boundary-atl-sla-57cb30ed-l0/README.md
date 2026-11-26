# 3 NM State Waters Boundary — ATL SLA

WorldWideView Rust data-source package for `arcgis.57cb30edef3b.l0`.

ArcGIS FeatureServer layer 'ATL_SLA' from '3 NM State Waters Boundary'. The Submerged Lands Act boundary line and other cadastre information the BOEM produces are generated in accordance with 30 Code of Federal Regulations (CFR) Part 556.8 Subpart A, (formerly Part 256.8 Subpart A (2010)) to support Federal land ownership and mineral resource management.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57cb30edef3b44218942b0cd68fcb5f9
- Service: https://services.arcgis.com/acgZYxoN5Oj8pDLa/arcgis/rest/services/3_NM_State_Waters_Boundary/FeatureServer
- Layer: `ATL_SLA` (`esriGeometryPolyline`)
- Owner: `MRD_scdnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
