# Cabildo

WorldWideView Rust data-source package for `arcgis.1ff24da6c089.l0`.

ArcGIS FeatureServer layer 'CABILDO_' from 'perimetro_dron_04102021_11h_zonaoeste'. Perímetro de las coladas desarrollado mediante vuelo de drones el día 4 de octubre de 2021 a las 11 h en la zona oeste

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1ff24da6c0894eca998965b572ec5fe0
- Service: https://services.arcgis.com/hkQNLKNeDVYBjvFE/arcgis/rest/services/perimetro_dron_04102021_11h_zonaoeste/FeatureServer
- Layer: `CABILDO_` (`esriGeometryPolygon`)
- Owner: `cabildodelapalma`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
