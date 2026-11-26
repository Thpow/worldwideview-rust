# WhiteLake — Conservation Area

WorldWideView Rust data-source package for `arcgis.f52861765dff.l0`.

ArcGIS FeatureServer layer 'Conservation_Area' from 'WhiteLake'. The LDWF manages about 1.56 million acres of Wildlife Management Areas (WMAs), Refuges and Conservation Areas throughout the state. These public lands consist of a wide variety of habitat types. 9/12//2016

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f52861765dff45709bb8848a38709284
- Service: https://services1.arcgis.com/6euNCaGPCgCzgAVF/arcgis/rest/services/WhiteLake/FeatureServer
- Layer: `Conservation_Area` (`esriGeometryPolygon`)
- Owner: `LDWF_ArcGIS1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
