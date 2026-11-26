# Refugees 2019

WorldWideView Rust data-source package for `arcgis.05169fe048e2.l0`.

ArcGIS FeatureServer layer 'refugees_2019' from 'Refugees 2019'. 2019 UNHCR global refugee, asylum-seekers, and others. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05169fe048e2475cb623f30bbe378399
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/refugees_2019/FeatureServer
- Layer: `refugees_2019` (`esriGeometryPolygon`)
- Owner: `Esri_GeoInquiry_APHG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
