# Avalanche Data BRN South — Areas

WorldWideView Rust data-source package for `arcgis.534c96129805.l0`.

ArcGIS FeatureServer layer 'Areas' from 'Avalanche Data BRN South'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=534c9612980548bf8c631076794b32cc
- Service: https://services.arcgis.com/xYjDUN35YwdCEcMm/arcgis/rest/services/Avalanche_BRN_South/FeatureServer
- Layer: `Areas` (`esriGeometryPolygon`)
- Owner: `BGIS_DT_W20_NathanKneisel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
