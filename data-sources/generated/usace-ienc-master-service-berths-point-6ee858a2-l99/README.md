# USACE IENC Master Service — Berths POINT

WorldWideView Rust data-source package for `arcgis.6ee858a220a1.l99`.

ArcGIS FeatureServer layer 'BERTHS_POINT' from 'USACE_IENC_Master_Service'. IENC Data web map Service. USACE Inland Electronic Navigational Charts (IENC) data as an esri Map Service. Data set includes all IENC vector data in its entirety. (16-Nov-26)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ee858a220a143a48c8d40a6cf0d3680
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/USACE_IENC_Master_Service/FeatureServer
- Layer: `BERTHS_POINT` (`esriGeometryPoint`)
- Owner: `usace_agc_dkd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
