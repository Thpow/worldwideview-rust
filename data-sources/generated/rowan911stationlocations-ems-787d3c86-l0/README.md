# Rowan911 Station Locations — EMS

WorldWideView Rust data-source package for `arcgis.787d3c8604c2.l0`.

ArcGIS FeatureServer layer 'EMS' from 'Rowan911StationLocations'. Benchmark locations for initiating drivetime analysis for emergency Calls.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=787d3c8604c2483f8ffad4037d8214cd
- Service: https://services3.arcgis.com/lwqPl6kobtfot3r5/arcgis/rest/services/Rowan911StationLocations/FeatureServer
- Layer: `EMS` (`esriGeometryPoint`)
- Owner: `columbus`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
