# Port and Port Statistical Areas — Ports

WorldWideView Rust data-source package for `arcgis.b7fd6cec8d8c.l0`.

ArcGIS FeatureServer layer 'Ports' from 'Port and Port Statistical Areas'. The Port and Port Statistical Area web service allows users to visualize and access two USACE enterprise-wide feature classes: the Port Feature Class and the Port Statistical Area Feature Class, both of which include polygon geometries used to generate statistics for commerce data and vessel movements. The GIS service includes attributes such as po

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7fd6cec8d8c43e4a141d24170e6d82f
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/Port_Statistical_Area/FeatureServer
- Layer: `Ports` (`esriGeometryPolygon`)
- Owner: `usace_iwr_cac`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
