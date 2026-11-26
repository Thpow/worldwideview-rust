# EV Station Data Entry — EV Station

WorldWideView Rust data-source package for `arcgis.fd906f61036a.l0`.

ArcGIS FeatureServer layer 'EV Station' from 'EV Station Data Entry'. This data is edited by the public to provide input for possible future SCL EV charging stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd906f61036a49189ec65c17ae47bce9
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/EV_Station_Data_Entry_/FeatureServer
- Layer: `EV Station` (`esriGeometryPoint`)
- Owner: `CityLight_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
