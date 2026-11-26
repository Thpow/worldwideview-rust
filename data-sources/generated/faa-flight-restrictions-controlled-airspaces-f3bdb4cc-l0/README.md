# FAA Flight Restrictions — Controlled Airspaces

WorldWideView Rust data-source package for `arcgis.f3bdb4cc1aa6.l0`.

ArcGIS FeatureServer layer 'Controlled Airspaces' from 'FAA Flight Restrictions'. This is a FAA sourced map that displays federal flight restrictions in Hampton Roads.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f3bdb4cc1aa6483ab7b49dbdad0147fe
- Service: https://services6.arcgis.com/SiUAoHzWN11AIADA/arcgis/rest/services/FAA_Flight_Restrictions/FeatureServer
- Layer: `Controlled Airspaces` (`esriGeometryPolygon`)
- Owner: `longze_nngov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
