# Facilities (Santa Cruz County GIS)

WorldWideView Rust data-source package for `arcgis.cce76cc9fc86.l0`.

ArcGIS FeatureServer layer 'Facilities' from 'Facilities'. The facilities layer represents various types of facilities throughout Santa Cruz County. This layer is managed by the Information Services Department and is primarily utilized for disaster preparedness mapping and surveys.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cce76cc9fc8642a2824491eaa002ce7f
- Service: https://services1.arcgis.com/jJfZghspGKh8J9Jm/arcgis/rest/services/Facilities/FeatureServer
- Layer: `Facilities` (`esriGeometryPoint`)
- Owner: `SantaCruzCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
