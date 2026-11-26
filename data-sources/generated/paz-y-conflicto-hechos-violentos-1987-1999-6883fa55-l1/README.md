# Paz y conflicto

WorldWideView Rust data-source package for `arcgis.6883fa552a8c.l1`.

ArcGIS FeatureServer layer 'Hechos violentos 1987-1999' from 'Paz y conflicto'. Geovisor Buenaventura Junio 2020

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6883fa552a8c468d80baa15b79a7cdea
- Service: https://services9.arcgis.com/pZylgd2zhNey2qXF/arcgis/rest/services/Paz_y_conflicto/FeatureServer
- Layer: `Hechos violentos 1987-1999` (`esriGeometryPoint`)
- Owner: `geovisoresiei_PUJCali`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
