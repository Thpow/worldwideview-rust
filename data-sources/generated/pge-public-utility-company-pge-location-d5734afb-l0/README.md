# PGE - Public Utility Company — PGE Location

WorldWideView Rust data-source package for `arcgis.d5734afb8cbc.l0`.

ArcGIS FeatureServer layer 'PGE Location' from 'PGE - Public Utility Company'. Layer reference to PGE's Public Data (Transmission lines, structures and right of ways). Pole data is updated weekly by PGE.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5734afb8cbc45e5aa43920552a4c564
- Service: https://services6.arcgis.com/eqsXlDArbs19VWhn/ArcGIS/rest/services/Public_Data/FeatureServer
- Layer: `PGE Location` (`esriGeometryPoint`)
- Owner: `Marion_County`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
