# Drought (Current) — Hexgrid alldata

WorldWideView Rust data-source package for `arcgis.6658bf276370.l0`.

ArcGIS FeatureServer layer 'Hexgrid_alldata' from 'Drought (Current)'. SPEI_Indexed_drought_levels_basline Phase 1.5 data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6658bf27637042bd8b6972aceffb2753
- Service: https://services-eu1.arcgis.com/NPIbx47lsIiu2pqz/arcgis/rest/services/SPEI_Indexed_drought_levels_baseline/FeatureServer
- Layer: `Hexgrid_alldata` (`esriGeometryPolygon`)
- Owner: `NationalTrust.Public`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
