# GNS Science Active Faults Database 2020 — NZAFD Oct 2020

WorldWideView Rust data-source package for `arcgis.5426215256fe.l0`.

ArcGIS FeatureServer layer 'NZAFD_Oct_2020' from 'GNS Science Active Faults Database 2020'. Metadata was sourced from GNS Science. GNS Science. (2016). New Zealand Active Faults Database 1:250,000 scale [Data set]. GNS Science.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5426215256fe463fae619407b35ece93
- Service: https://services-ap1.arcgis.com/yyrYh21IhoN6nZ8C/arcgis/rest/services/AFDB_GNS/FeatureServer
- Layer: `NZAFD_Oct_2020` (`esriGeometryPolyline`)
- Owner: `AF8_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
