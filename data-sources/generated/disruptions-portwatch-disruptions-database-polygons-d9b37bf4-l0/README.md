# Disruptions — portwatch disruptions database polygons

WorldWideView Rust data-source package for `arcgis.d9b37bf4b210.l0`.

ArcGIS FeatureServer layer 'portwatch_disruptions_database_polygons' from 'Disruptions'. We use the Global Disaster Alert and Coordination System (GDACS) service to collect information on natural disasters (earthquakes, tsunamis, tropical cyclones, floods, volcano, or droughts). Other types of disruptions are also included, such as those caused by geopolitical tensions. We intersect disaster areas with our ports and chokepoints to iden

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d9b37bf4b2104c85aebdcc0c1d8a2ab7
- Service: https://services9.arcgis.com/weJ1QsnbMYJlCHdG/arcgis/rest/services/portwatch_disruptions_database/FeatureServer
- Layer: `portwatch_disruptions_database_polygons` (`esriGeometryPolygon`)
- Owner: `IMF-portwatch_imf_dataviz`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
