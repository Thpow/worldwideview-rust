# Endangered Species Range Areas

WorldWideView Rust data-source package for `arcgis.2c0a74713eb0.l1`.

ArcGIS FeatureServer layer 'Endangered Species Range Areas' from 'Endangered Species Range Areas'. This feature service depicts designated range data for species listed under Section 7 of the Endangered Species Act (ESA). Delineated by the U.S. Fish & Wildlife Service and National Oceanic & Atmospheric Organization, the associated polygons are enhanced with field attributes supporting ESA implementation by the U.S. Environmental Protection Agenc

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c0a74713eb04ae5921fca27c854a331
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Species_Ranges/FeatureServer
- Layer: `Endangered Species Range Areas` (`esriGeometryPolygon`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
