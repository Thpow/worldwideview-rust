# Low Income Community Census Tracts - 2016 ACS — Opportunity Zone Tracts

WorldWideView Rust data-source package for `arcgis.92e085b09533.l0`.

ArcGIS FeatureServer layer 'Opportunity_Zone_Tracts' from 'Low Income Community Census Tracts - 2016 ACS'. This layer contains data from the US Census at the Census Tract level pertaining to poverty and median family income information. 2012-2016 ACS estimates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=92e085b0953348a2857d3d3dac930337
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/Census_Tracts_Opportunity_Zones_2016Census/FeatureServer
- Layer: `Opportunity_Zone_Tracts` (`esriGeometryPolygon`)
- Owner: `lisaberry_UO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
