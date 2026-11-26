# Military Surface Grid Area — Military Surface Grid Areas

WorldWideView Rust data-source package for `arcgis.f9b3e9189434.l0`.

ArcGIS FeatureServer layer 'Military Surface Grid Areas' from 'Military Surface Grid Area'. This data set, one of many that are part of the Navy Common Operational Picture, facilitates collaborative planning and enhances situational awareness.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9b3e91894344017a8caddc407231ac3
- Service: https://coast.noaa.gov/arcgis/rest/services/Hosted/MilitarySurfaceGridAreas/FeatureServer
- Layer: `Military Surface Grid Areas` (`esriGeometryPolygon`)
- Owner: `marinecadastre_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
