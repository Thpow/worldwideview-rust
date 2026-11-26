# Infrastructure Projects Public — Infrastructure Projects (cbouse@bendoregon.gov bendoregon)

WorldWideView Rust data-source package for `arcgis.4138d27ad61b.l25`.

ArcGIS FeatureServer layer 'InfrastructureProjects' from 'InfrastructureProjects_Public'. A feature layer of Infrastructure projects identified by project leads responsible for maintenance and improvement of public infrastructure. View intended for public use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4138d27ad61b4a329df10181a3ec3e9b
- Service: https://services5.arcgis.com/JisFYcK2mIVg9ueP/arcgis/rest/services/InfrastructureProjects_Public/FeatureServer
- Layer: `InfrastructureProjects` (`esriGeometryPolygon`)
- Owner: `cbouse@bendoregon.gov_bendoregon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
