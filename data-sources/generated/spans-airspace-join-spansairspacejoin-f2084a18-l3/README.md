# Spans Airspace Join

WorldWideView Rust data-source package for `arcgis.f2084a181122.l3`.

ArcGIS FeatureServer layer 'SpansAirspaceJoin' from 'Spans Airspace Join'. A polygon feature class representing spans of the Miami Metrorail system with minimum airspace joined from the FAA UAS Facilities Map layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2084a181122474b89acc2b623c8f31d
- Service: https://services6.arcgis.com/JLFFzWH5zlcBPpfO/arcgis/rest/services/Spans_Airspace_Join/FeatureServer
- Layer: `SpansAirspaceJoin` (`esriGeometryPolygon`)
- Owner: `GIS1digitalE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
