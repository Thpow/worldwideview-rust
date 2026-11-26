# Airspace Surfaces and RPZs — Airport Safety Areas

WorldWideView Rust data-source package for `arcgis.132c61fe8dc7.l5`.

ArcGIS FeatureServer layer 'Airport Safety Areas' from 'Airspace Surfaces and RPZs'. This feature layer maintains all airport safety areas mapped across the Minnesota state aviation system including MnDOT clear zones, FAA Part 77 surfaces, and Runway Protection Zones (RPZs).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=132c61fe8dc7419aafb5232134290692
- Service: https://services.arcgis.com/qWbGMYB49y8mLbRt/arcgis/rest/services/Airspace_Surfaces_and_RPZs_view/FeatureServer
- Layer: `Airport Safety Areas` (`esriGeometryPolygon`)
- Owner: `damir.hrnjez_mndot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
