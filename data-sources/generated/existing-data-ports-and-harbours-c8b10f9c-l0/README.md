# Existing Data — Ports and Harbours

WorldWideView Rust data-source package for `arcgis.c8b10f9c01e0.l0`.

ArcGIS FeatureServer layer 'Ports and Harbours' from 'Existing Data'. MMO

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8b10f9c01e04a81b40a362cbe8b0504
- Service: https://services6.arcgis.com/7sEZiHncz1HK9dhD/arcgis/rest/services/New_Data/FeatureServer
- Layer: `Ports and Harbours` (`esriGeometryPoint`)
- Owner: `ABPmer_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
