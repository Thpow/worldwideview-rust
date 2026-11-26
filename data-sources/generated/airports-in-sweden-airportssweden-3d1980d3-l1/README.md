# Airports in Sweden — Airports Sweden

WorldWideView Rust data-source package for `arcgis.3d1980d31888.l1`.

ArcGIS FeatureServer layer 'AirportsSweden' from 'Airports in Sweden'. Airports and flight statistics. Additionally, Copenhagen Airport and Oslo Airport are included.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d1980d318884b9997a4c905318db572
- Service: https://services9.arcgis.com/OnRnsyKWnyLAKiXH/arcgis/rest/services/Airports_in_Sweden/FeatureServer
- Layer: `AirportsSweden` (`esriGeometryPoint`)
- Owner: `Business_Sweden`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
