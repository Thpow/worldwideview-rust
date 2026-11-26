# Principal Ports RAPT — Principal Ports

WorldWideView Rust data-source package for `arcgis.b8e05de3bc86.l14`.

ArcGIS FeatureServer layer 'Principal_Ports' from 'Principal Ports RAPT'. The principal port file contains USACE port codes, geographic location, names, and commodity tonnage summaries (total tons, domestic, foreign, imports and exports) for principal USACE ports for CY 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8e05de3bc8642c989a8ad62b8db4fd8
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/Principal_Ports_RAPT/FeatureServer
- Layer: `Principal_Ports` (`esriGeometryPolygon`)
- Owner: `FEMA_HQ_Preparedness_NIC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
