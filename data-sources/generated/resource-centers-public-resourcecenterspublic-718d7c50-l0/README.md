# Resource Centers (Public): ResourceCentersPublic

WorldWideView Rust data-source package for `arcgis.718d7c502004.l0`.

ArcGIS FeatureServer layer 'ResourceCentersPublic' from 'Resource Centers (Public)'. This feature service is for the Resource Centers in Marin County which includes TEPs / temporary evacuation points, charging centers, warming / cooling / clean air centers, etc. The data is fed realtime from the Marin OEM WebEOC Resource Center board. The layer is filtered to show only activated resource centers (even if they're not open at the tim

- ArcGIS item: https://www.arcgis.com/home/item.html?id=718d7c5020044ba3bba36e4a651f0a5a
- Service: https://services6.arcgis.com/T8eS7sop5hLmgRRH/arcgis/rest/services/ResourceCentersPublic/FeatureServer
- Layer: `ResourceCentersPublic` (`esriGeometryPoint`)
- Owner: `OEM_MarinCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
