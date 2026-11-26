# FWS National Realty Boundaries — FWS Boundaries

WorldWideView Rust data-source package for `arcgis.745ed874c139.l0`.

ArcGIS FeatureServer layer 'FWSBoundaries' from 'FWS National Realty Boundaries'. This data set depicts the external boundary of lands and waters administered by the U.S. Fish and Wildlife Service including National Wildlife Refuges, National Fish Hatcheries, FWS administrative sites, and other conservation areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=745ed874c1394da3a9aae50267c9e049
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/National_Wildlife_Refuge_System_Boundaries/FeatureServer
- Layer: `FWSBoundaries` (`esriGeometryPolygon`)
- Owner: `paul_hoeffler@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
