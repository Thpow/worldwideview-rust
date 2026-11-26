# street sweeping locations

WorldWideView Rust data-source package for `arcgis.feb7d112d453.l0`.

ArcGIS FeatureServer layer 'street_sweeping_locations' from 'street_sweeping_locations'. This feature class defines/describes the extent and boundaries of the Street Sweeping Areas for use in GIS mapping and geospatial analysis. The Street Sweeping areas also support the relating of properties (hence addresses) to the correlating Street Sweeping Schedule for use in the City's data warehousing and central address systems; Street Mainten

- ArcGIS item: https://www.arcgis.com/home/item.html?id=feb7d112d453452cb039000bf7a7ce4e
- Service: https://services1.arcgis.com/k3vhq11XkBNeeOfM/arcgis/rest/services/street_sweeping_locations/FeatureServer
- Layer: `street_sweeping_locations` (`esriGeometryPolygon`)
- Owner: `chad.phillips_cor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
