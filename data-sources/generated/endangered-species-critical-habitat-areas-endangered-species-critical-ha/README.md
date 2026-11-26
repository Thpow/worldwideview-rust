# Endangered Species Critical Habitat Areas

WorldWideView Rust data-source package for `arcgis.d46156cc921d.l1`.

ArcGIS FeatureServer layer 'Endangered Species Critical Habitat Areas' from 'Endangered Species Critical Habitat Areas'. This feature class depicts designated critical habitat data for species listed under the Endangered Species Act (ESA). Delineated by the U.S. Fish & Wildlife Service and National Oceanic & Atmospheric Administration, the associated polygons are enhanced with field attributes supporting ESA implementation by the U.S. Environmental Protection Agency.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d46156cc921d4b41923c70c280b82458
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Critical_Habitat/FeatureServer
- Layer: `Endangered Species Critical Habitat Areas` (`esriGeometryPolygon`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
