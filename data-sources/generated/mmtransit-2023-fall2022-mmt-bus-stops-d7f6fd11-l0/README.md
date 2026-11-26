# MMTransit 2023 — Fall2022 MMT Bus Stops

WorldWideView Rust data-source package for `arcgis.d7f6fd1128a2.l0`.

ArcGIS FeatureServer layer 'Fall2022_MMT_Bus_Stops' from 'MMTransit_2023'. This feature layer includes the most updated (June 2023) Mountain Metro Transit Layer including routes and bus stops.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d7f6fd1128a243b2b3fc4eb8c0b6025e
- Service: https://services1.arcgis.com/V0JDguEsaeBdf94U/arcgis/rest/services/MMTransit_2023/FeatureServer
- Layer: `Fall2022_MMT_Bus_Stops` (`esriGeometryPoint`)
- Owner: `Theresa.Randall@coloradosprings.gov_coloradosprings`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
