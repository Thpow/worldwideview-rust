# Military Special Use Airspace

WorldWideView Rust data-source package for `arcgis.c02de89cbc81.l0`.

ArcGIS FeatureServer layer 'Military Special Use Airspace' from 'Military Special Use Airspace'. This data set, one of many that are part of the Navy Common Operational Picture, facilitates collaborative planning and enhances situational awareness.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c02de89cbc814a3789989e1b1235a577
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/MilitarySpecialUseAirspace/FeatureServer
- Layer: `Military Special Use Airspace` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
