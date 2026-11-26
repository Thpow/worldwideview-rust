# NWB - Wegvakken: Wegvakken

WorldWideView Rust data-source package for `arcgis.36486316f867.l0`.

ArcGIS FeatureServer layer 'Wegvakken' from 'NWB - Wegvakken'. Deze feature layer bevat de wegvakken van het Nationaal Wegenbestand (NWB).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36486316f8674b3fa15c9ee2b2d8ecd7
- Service: https://services.arcgis.com/nSZVuSZjHpEZZbRo/arcgis/rest/services/NWB_Wegvakken/FeatureServer
- Layer: `Wegvakken` (`esriGeometryPolyline`)
- Owner: `Esri_NL_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
