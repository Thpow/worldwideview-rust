# NZ Controlled Airspace (Prototype) — Controlled Airspace

WorldWideView Rust data-source package for `arcgis.576e28d45c1a.l0`.

ArcGIS FeatureServer layer 'Controlled Airspace' from 'NZ Controlled Airspace (Prototype)'. NZ Controlled Airspace from various ArcGIS Online Sources

- ArcGIS item: https://www.arcgis.com/home/item.html?id=576e28d45c1a4c628fec83b7a6b0d8ab
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/NZ_Flight_Zones_(Prototype)/FeatureServer
- Layer: `Controlled Airspace` (`esriGeometryPolygon`)
- Owner: `nzemgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
