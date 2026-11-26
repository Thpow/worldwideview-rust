# Ports (ajohnso40)

WorldWideView Rust data-source package for `arcgis.d6b37d177a88.l4`.

ArcGIS FeatureServer layer 'Ports' from 'Ports'. This dataset shows sea level rise (SLR) exposure to various transportation infrastructure (airports, seaports, spaceports, and freight terminals) in Florida. This dataset was created for the 2025 update of the Sea Level Scenario Sketch Planning Tool. The purpose of the Sea Level Scenario Sketch Planning Tool is to help identify transportation infra

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d6b37d177a8849329aa46f4aeeb03ada
- Service: https://services7.arcgis.com/dDLFlG1wUG0M1opa/arcgis/rest/services/Ports/FeatureServer
- Layer: `Ports` (`esriGeometryPolygon`)
- Owner: `ajohnso40`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
