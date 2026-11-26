# PGE ICA — Substations

WorldWideView Rust data-source package for `arcgis.4c7d8a97cff2.l0`.

ArcGIS FeatureServer layer 'Substations' from 'PGE_ICA'. Pacific Gas & Electric Integration Capacity Analysis mapping layers detailing generation and transmission voltage data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c7d8a97cff246cba5d58e7a5944dbc2
- Service: https://services1.arcgis.com/VAI453sU9tG9rSmh/arcgis/rest/services/PGE_ICA/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `Maps.com_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
