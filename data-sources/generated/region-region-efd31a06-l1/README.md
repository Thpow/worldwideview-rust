# Region: Region

WorldWideView Rust data-source package for `arcgis.efd31a061c1c.l1`.

ArcGIS FeatureServer layer 'Region' from 'Region'. Guyana Region Boundaries provides a 2021 boundary with a total population count. The 2021 boundaries are provided by Michael Bauer Research GmbH.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=efd31a061c1c400da780cedebe8e3173
- Service: https://services5.arcgis.com/Rh3p6jlaIKVa2VfP/arcgis/rest/services/Region/FeatureServer
- Layer: `Region` (`esriGeometryPolygon`)
- Owner: `EnetAthenaAli`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
