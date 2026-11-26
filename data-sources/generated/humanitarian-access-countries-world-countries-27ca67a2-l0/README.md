# Humanitarian Access Countries — World Countries

WorldWideView Rust data-source package for `arcgis.27ca67a2a011.l0`.

ArcGIS FeatureServer layer 'World_Countries' from 'Humanitarian Access Countries'. World Countries provides a detailed basemap layer for the countries of the world. It has been designed to be used as a basemap and includes a Disputed Boundaries layer that can be used to edit boundaries to fit your needs. It has fields for local and official names and country codes, along with capital, continent, and display fields. Particularly u

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27ca67a2a0114679848bb63896f51049
- Service: https://services8.arcgis.com/QoIlVkvNVIVJsiHu/arcgis/rest/services/Humanitarian_Access_Countries/FeatureServer
- Layer: `World_Countries` (`esriGeometryPolygon`)
- Owner: `marbleheadgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
