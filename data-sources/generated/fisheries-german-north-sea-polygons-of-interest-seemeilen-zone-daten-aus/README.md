# Fisheries German North Sea Polygons of Interest — Seemeilen Zone Daten aus KRAFI 2014

WorldWideView Rust data-source package for `arcgis.168318ebfd11.l11`.

ArcGIS FeatureServer layer 'Seemeilen Zone Daten aus KRAFI 2014' from 'Fisheries German North Sea Polygons of Interest'. Grouped hosted feature layer composed of several areas of interest polygon feature layers within the German North Sea EEZ. There are nine datasets within this feature layer listed below.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=168318ebfd114fd5a7f2db69c6ab6579
- Service: https://services1.arcgis.com/RTK5Unh1Z71JKIiR/arcgis/rest/services/Fisheries_Nordsee_Polygons_MAPSS/FeatureServer
- Layer: `Seemeilen Zone Daten aus KRAFI 2014` (`esriGeometryPolyline`)
- Owner: `WWF_Globil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
