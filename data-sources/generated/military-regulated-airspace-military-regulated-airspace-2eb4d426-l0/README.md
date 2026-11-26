# Military Regulated Airspace

WorldWideView Rust data-source package for `arcgis.2eb4d426fd18.l0`.

ArcGIS FeatureServer layer 'Military Regulated Airspace' from 'Military Regulated Airspace'. This data set, one of many that are part of the Navy Common Operational Picture, facilitates collaborative planning and enhances situational awareness.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2eb4d426fd1840379188d6ffd422719d
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/MilitaryRegulatedAirspace/FeatureServer
- Layer: `Military Regulated Airspace` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
