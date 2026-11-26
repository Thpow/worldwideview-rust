# Micims Airports

WorldWideView Rust data-source package for `arcgis.866d40be7b64.l0`.

ArcGIS FeatureServer layer 'Airports' from 'MICIMS_Airports'. Airports

- ArcGIS item: https://www.arcgis.com/home/item.html?id=866d40be7b6442d0b2d6da2ea43350e2
- Service: https://services5.arcgis.com/ZqUZ99cjRiEOyN05/arcgis/rest/services/MICIMS_Airports/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `msp.seocgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
