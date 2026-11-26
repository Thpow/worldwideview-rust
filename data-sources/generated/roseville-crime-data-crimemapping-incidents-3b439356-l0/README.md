# Roseville Crime Data — Crime Mapping Incidents

WorldWideView Rust data-source package for `arcgis.3b439356bf26.l0`.

ArcGIS FeatureServer layer 'CrimeMapping_Incidents' from 'Roseville Crime Data'. Roseville crime map data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b439356bf264e6daf0562f88e8846be
- Service: https://services1.arcgis.com/yIZWbv8PF0WADSXn/arcgis/rest/services/CrimeMapping/FeatureServer
- Layer: `CrimeMapping_Incidents` (`esriGeometryPoint`)
- Owner: `CityofRoseville`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
