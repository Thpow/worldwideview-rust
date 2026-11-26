# Gravity Mains

WorldWideView Rust data-source package for `arcgis.c1e5ac2e2e93.l0`.

ArcGIS FeatureServer layer 'Gravity Mains' from 'Gravity Mains'. This layer contains the Gravity Mains in the City of Round Rock.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c1e5ac2e2e934247a98cee194affa7d9
- Service: https://services.arcgis.com/KaARkuoKF9vrGr3P/arcgis/rest/services/Gravity_Mains/FeatureServer
- Layer: `Gravity Mains` (`esriGeometryPolyline`)
- Owner: `roundrockgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
