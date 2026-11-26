# BLM Natl MLRS Oil and Gas Leases

WorldWideView Rust data-source package for `arcgis.ce26353f9cf7.l0`.

ArcGIS FeatureServer layer 'Oil and Gas Leases' from 'BLM Natl MLRS Oil and Gas Leases'. To geospatially represent oil and gas leases case group data within Mineral and Land Records System (MLRS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce26353f9cf74439b3619b5b410505e2
- Service: https://nlsdbpubgis.blm.gov/arcgishub/rest/services/HUB/BLM_Natl_MLRS_Oil_and_Gas_Leases/FeatureServer
- Layer: `Oil and Gas Leases` (`esriGeometryPolygon`)
- Owner: `blm_arcgis_hub_natl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
