# Oregon Wetland Database — I LWI Wetlands

WorldWideView Rust data-source package for `arcgis.c2f5f74b4e6a.l0`.

ArcGIS FeatureServer layer 'I_LWI_Wetlands' from 'Oregon Wetland Database'. The Oregon Wetlands Database is a key component of the Oregon Wetland Explorer data portal, and is intended to (1) serve as a framework for storing and disseminating information on the state's wetlands, and (2) promote comprehensive monitoring, assessment, conservation, and restoration of Oregon's greatest wetlands. The 2019 release is an update to

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c2f5f74b4e6a4d4f86b4e2bd9f6fe872
- Service: https://services8.arcgis.com/8PAo5HGmvRMlF2eU/arcgis/rest/services/Oregon_Wetlands_NWI/FeatureServer
- Layer: `I_LWI_Wetlands` (`esriGeometryPolygon`)
- Owner: `OR_FRAMEWORK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
