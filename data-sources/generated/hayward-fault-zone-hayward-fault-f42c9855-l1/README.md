# Hayward Fault Zone — Hayward Fault

WorldWideView Rust data-source package for `arcgis.f42c98559468.l1`.

ArcGIS FeatureServer layer 'Hayward Fault' from 'Hayward Fault Zone'. The Hayward Fault Zone is a geologic fault zone centered around the 74 mile long Hayward Fault, capable of delivering massive earthquakes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f42c985594684f38883c73d2b4260f61
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/Hayward_Fault_Zone/FeatureServer
- Layer: `Hayward Fault` (`esriGeometryPolyline`)
- Owner: `Ferrar@FracTracker.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
