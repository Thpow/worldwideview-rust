# MKE FHVI

WorldWideView Rust data-source package for `arcgis.00e5d9eb085a.l0`.

ArcGIS FeatureServer layer 'MKE_FHVI' from 'MKE_FHVI'. Flood Health Vulnerability Index created by the New School's Urban Systems Lab in collaboration with Groundwork Milwaukee and Wisconsin Health Professionals for Climate Action.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00e5d9eb085a4e6d990bf65532c4e0ec
- Service: https://services6.arcgis.com/StPsG80YRtvnlCJ8/arcgis/rest/services/MKE_FHVI/FeatureServer
- Layer: `MKE_FHVI` (`esriGeometryPolygon`)
- Owner: `LawrenceGWMKE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
