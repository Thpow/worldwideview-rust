# Cabildo (cabildodelapalma)

WorldWideView Rust data-source package for `arcgis.eeb31de1903d.l0`.

ArcGIS FeatureServer layer 'CABILDO_' from 'perimetro_dron_211002_19h'. Perímetro de las coladas calculado mediante vuelo de drones el día 2 de octubre de 2021 a las 19 h

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eeb31de1903d4025875eb8c934c1208a
- Service: https://services.arcgis.com/hkQNLKNeDVYBjvFE/arcgis/rest/services/perimetro_dron_02102021_19h/FeatureServer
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
