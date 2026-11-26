# Blowing Rock Parking — Handicap Parking

WorldWideView Rust data-source package for `arcgis.5db00256a962.l0`.

ArcGIS FeatureServer layer 'Handicap Parking' from 'Blowing_Rock_Parking'. This feature service is intended to provide visitors with information on public parking and restroom locations in the Town of Blowing Rock.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5db00256a9624cc38e0d162c80c9a98d
- Service: https://services5.arcgis.com/qWbsNTne6eidnUv9/arcgis/rest/services/Blowing_Rock_Parking/FeatureServer
- Layer: `Handicap Parking` (`esriGeometryPoint`)
- Owner: `BRPlanner`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
