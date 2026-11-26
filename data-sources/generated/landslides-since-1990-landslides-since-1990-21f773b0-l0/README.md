# Landslides since 1990

WorldWideView Rust data-source package for `arcgis.21f773b00203.l0`.

ArcGIS FeatureServer layer 'Landslides since 1990' from 'Landslides since 1990'. These data were produced to provide attribute and spatial information on landslides in Washington State. This data is non-regulatory and is intended for informational purposes. It may not be suitable for legal, engineering, forestry, or surveying purposes; but it is intended to assist planners, homeowners, regulators, and others by identifying area

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21f773b002034d20a147a619c401f21b
- Service: https://services3.arcgis.com/0IbpLwS460cn4psv/arcgis/rest/services/Landslides_since_1990/FeatureServer
- Layer: `Landslides since 1990` (`esriGeometryPolygon`)
- Owner: `kerwin_claire`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
