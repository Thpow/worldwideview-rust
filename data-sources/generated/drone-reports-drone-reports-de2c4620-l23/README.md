# Drone Reports: Drone Reports

WorldWideView Rust data-source package for `arcgis.de2c4620c616.l23`.

ArcGIS FeatureServer layer 'Drone Reports' from 'Drone Reports'. The purpose of this data package is to plot known sightings of unmanned aircraft that may be of concern to the public.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de2c4620c6164bc0a8ed226cab5ec565
- Service: https://services.arcgis.com/OeCRCKr7XFYQNdyJ/arcgis/rest/services/Drone_Reports/FeatureServer
- Layer: `Drone Reports` (`esriGeometryPoint`)
- Owner: `s2underground_2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
