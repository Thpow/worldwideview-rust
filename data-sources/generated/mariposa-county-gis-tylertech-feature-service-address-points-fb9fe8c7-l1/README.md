# Mariposa County GIS TylerTech Feature Service — Address Points

WorldWideView Rust data-source package for `arcgis.fb9fe8c7ea05.l1`.

ArcGIS FeatureServer layer 'Address_Points' from 'Mariposa County GIS TylerTech FEATURE SERVICE'. October 2024 version of Feature Service published for TylerTech integration. Now featuring layers used in Geo Rules. Parcel and Addresses updated daily. Other layers only updated as necessary. Used in Tyler Tech EPL launched on December 9th, 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb9fe8c7ea054250a67f9bfa739fef7e
- Service: https://services2.arcgis.com/wEula7SYiezXcdRv/arcgis/rest/services/Mariposa_County_GIS_TylerTech_FEATURE_SERVICE/FeatureServer
- Layer: `Address_Points` (`esriGeometryPoint`)
- Owner: `MariposaCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
